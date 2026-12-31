//! Private, local session format. The existing MAT export stays numeric.
//! A mixed snapshot has an 8-byte magic, a u32 LE JSON length, a typed
//! text map and, optionally, a canonical v1 MAT payload. Never execute source.
mod objects;

use super::{mat, summary, value, Result, Session, Value};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use value::Data;

const RANDOM: &[u8] = b"MFVR0001";
const PREFIX: &[u8] = b"MFVS0002";
const LIMIT: usize = 2 * 1024 * 1024;

#[derive(Serialize, Deserialize)]
enum TextValue {
    Char(String),
    Missing,
    Strings(usize, usize, Vec<Option<String>>),
}

impl Session {
    // Only compact the recovery log when the MAT round-trip is lossless.
    // This is an in-memory operation, with no path or filesystem access.
    pub(super) fn checkpoint(&self) -> Option<Vec<u8>> {
        // A legacy MAT-only recovery frame cannot restore the draw cursor.
        if self.references.random.is_some() {
            return None;
        }
        self.numeric_frame()
    }
    fn numeric_frame(&self) -> Option<Vec<u8>> {
        use value::Data;
        let mut budget = 65536usize;
        if self.vars.len() > 128 {
            return None;
        }
        for item in self.vars.values() {
            let Data::Num(m) = item else {
                return None;
            };
            if m.single {
                return None;
            }
            budget = budget.checked_sub(m.data.len())?;
        }
        let bytes = self.save().ok()?;
        let copy = mat::read(&bytes).ok()?.vars;
        if copy.len() != self.vars.len() {
            return None;
        }
        for (name, item) in &self.vars {
            let (Data::Num(a), Data::Num(b)) = (item, copy.get(name)?) else {
                return None;
            };
            if (a.rows, a.cols, a.logical) != (b.rows, b.cols, b.logical)
                || a.complex() != b.complex()
                || a.data.len() != b.data.len()
                || !a.data.iter().zip(&b.data).all(|(x, y)| {
                    x.re.to_bits() == y.re.to_bits() && x.im.to_bits() == y.im.to_bits()
                })
            {
                return None;
            }
        }
        Some(bytes)
    }

    pub(super) fn snapshot(&self) -> Option<Vec<u8>> {
        let Some(stream) = &self.references.random else {
            return self.workspace_frame();
        };
        let mut result = RANDOM.to_vec();
        stream.encode(&mut result);
        let payload = if self.vars.is_empty() {
            Vec::new()
        } else {
            self.workspace_frame()?
        };
        result.extend((payload.len() as u32).to_le_bytes());
        result.extend(payload);
        (result.len() <= LIMIT).then_some(result)
    }
    fn workspace_frame(&self) -> Option<Vec<u8>> {
        if self.vars.len() > 128 {
            return None;
        }
        // A real MAT plane discards the sign of a zero imaginary component.
        // Preserve the original IEEE words without relaxing the round-trip check.
        if self.vars.values().any(objects::needs_signed_plane) {
            return objects::encode(self);
        }
        if self.vars.values().any(|v| {
            matches!(
                v,
                Data::Sparse(_)
                    | Data::Tensor(..)
                    | Data::EmptyRow
                    | Data::Vacant(..)
                    | Data::Integer(..)
            ) || matches!(v,Data::Num(m) if m.single)
        }) {
            return objects::encode(self);
        }
        if self.vars.values().all(|v| matches!(v, Data::Num(_))) {
            return self.numeric_frame();
        }
        if self.vars.values().any(|v| {
            matches!(
                v,
                Data::Object(..)
                    | Data::Reference(..)
                    | Data::Objects(..)
                    | Data::Cells(..)
                    | Data::Record(..)
                    | Data::Records(..)
            )
        }) {
            return objects::encode(self);
        }
        let mut numeric = Self::default();
        let mut text = BTreeMap::new();
        let mut budget = 65536usize;
        let mut chars = 256 * 1024usize;
        for (name, item) in &self.vars {
            if !crate::script::valid_name(name) {
                return None;
            }
            let entry = match item {
                Data::Num(m) => {
                    budget = budget.checked_sub(m.data.len())?;
                    numeric.vars.insert(name.clone(), item.clone());
                    continue;
                }
                Data::Text(s) => {
                    chars = chars.checked_sub(s.len())?;
                    TextValue::Char(s.clone())
                }
                Data::Missing => TextValue::Missing,
                Data::Strings(r, c, v)
                    if *r > 0 && *c > 0 && r.checked_mul(*c) == Some(v.len()) =>
                {
                    budget = budget.checked_sub(v.len())?;
                    let mut a = Vec::with_capacity(v.len());
                    for x in v {
                        a.push(match x {
                            Data::Text(s) => {
                                chars = chars.checked_sub(s.len())?;
                                Some(s.clone())
                            }
                            Data::Missing => None,
                            _ => return None,
                        });
                    }
                    TextValue::Strings(*r, *c, a)
                }
                _ => return None,
            };
            text.insert(name, entry);
        }
        let payload = serde_json::to_vec(&text).ok()?;
        if payload.len() > 512 * 1024 {
            return None;
        }
        let mut frame = PREFIX.to_vec();
        frame.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        frame.extend(payload);
        if !numeric.vars.is_empty() {
            frame.extend(numeric.checkpoint()?);
        }
        (frame.len() <= LIMIT).then_some(frame)
    }

    fn decode(bytes: &[u8]) -> Option<(Self, Value)> {
        if bytes.len() > LIMIT {
            return None;
        }
        let original = bytes;
        let (random, bytes) = if let Some(raw) = bytes.strip_prefix(RANDOM) {
            let (rng, rest) = crate::script::uniform::Twister::decode(raw)?;
            let (len, body) = rest.split_at_checked(4)?;
            if u32::from_le_bytes(len.try_into().ok()?) as usize != body.len() {
                return None;
            }
            (Some(rng), body)
        } else {
            (None, bytes)
        };
        let mut candidate = Self::default();
        let mut response = serde_json::json!({"entries":[]});
        if let Some(raw) = bytes
            .strip_prefix(objects::PREFIX)
            .or_else(|| bytes.strip_prefix(objects::EXTENDED))
        {
            candidate = objects::decode(raw)?;
        } else if let Some(raw) = bytes.strip_prefix(PREFIX) {
            let n = u32::from_le_bytes(raw.get(..4)?.try_into().ok()?) as usize;
            if n > 512 * 1024 {
                return None;
            }
            let (json, mat) = raw[4..].split_at_checked(n)?;
            let texts: BTreeMap<String, TextValue> = serde_json::from_slice(json).ok()?;
            if texts.is_empty() || texts.len() > 128 {
                return None;
            }
            if !mat.is_empty() {
                response = candidate.open(mat, true).ok()?;
            }
            for (name, item) in texts {
                let v = match item {
                    TextValue::Char(s) => Data::Text(s),
                    TextValue::Missing => Data::Missing,
                    TextValue::Strings(r, c, a) => {
                        if r == 0 || c == 0 || r.checked_mul(c) != Some(a.len()) || a.len() > 65536
                        {
                            return None;
                        }
                        Data::Strings(
                            r,
                            c,
                            a.into_iter()
                                .map(|s| s.map_or(Data::Missing, Data::Text))
                                .collect(),
                        )
                    }
                };
                if candidate.vars.insert(name, v).is_some() {
                    return None;
                }
            }
        } else if !bytes.is_empty() || random.is_none() {
            if bytes.len() < 128 {
                return None;
            }
            response = candidate.open(bytes, true).ok()?;
        }
        // Reject noncanonical frames, duplicate keys and lossy round trips.
        response["vars"] = summary(&candidate.vars);
        candidate.references.random = random;
        (candidate.snapshot()?.as_slice() == original).then_some((candidate, response))
    }
    pub(super) fn restore_checkpoint(&mut self, bytes: &[u8]) -> Result<Value> {
        if !self.vars.is_empty() || self.references.random.is_some() {
            return Err("MFV_NOT_EMPTY".into());
        }
        let (candidate, response) = Self::decode(bytes).ok_or("MFV_INVALID_CHECKPOINT")?;
        *self = candidate;
        Ok(response)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn random_state_survives_rollback_recovery_and_mixed_frames() {
        for script in [
            "rng default;",
            "rng(1);a=rand(1,317);",
            "rng(23);b=rand(4);t='test';",
        ] {
            let mut s = Session::default();
            s.run(script).unwrap();
            let frame = s.snapshot().unwrap();
            assert!(s.checkpoint().is_none());
            assert!(s.run("z=rand(5);error('rollback');").is_err());
            assert_eq!(frame, s.snapshot().unwrap());
            let mut restored = Session::default();
            restored.restore_checkpoint(&frame).unwrap();
            assert_eq!(frame, restored.snapshot().unwrap());
            assert_eq!(
                s.run("z=rand(1,7);disp(z)").unwrap(),
                restored.run("z=rand(1,7);disp(z)").unwrap()
            );
            assert!(Session::default()
                .restore_checkpoint(&frame[..frame.len() - 1])
                .is_err());
            let mut broken = frame.clone();
            broken[8..12].fill(0);
            assert!(Session::default().restore_checkpoint(&broken).is_err());
            assert!(Session::default()
                .restore_checkpoint(&frame[..2400])
                .is_err());
        }
    }

    #[test]
    fn updated_handle_definition_after_restoring_previous_snapshot() {
        let mut files = BTreeMap::from([(
            "sensor.Counter".to_string(),
            "classdef Counter < handle\n properties\n Value=0\n end\n end".to_string(),
        )]);
        let mut s = Session::default();
        s.project("a=sensor.Counter();a.Value=19;b=a;", &files)
            .unwrap();
        let original = s.snapshot().unwrap();
        let mut restored = Session::default();
        restored.restore_checkpoint(&original).unwrap();
        let name = "sensor.Counter";
        files.insert(
            name.into(),
            files[name].replace("Value=0", "Value=0\n Factor=3"),
        );
        assert!(restored
            .project("b.Factor=9;assert(false);", &files)
            .is_err());
        assert_eq!(original, restored.snapshot().unwrap());
        let reply = restored
            .project("disp(b.Factor);a.Factor=5;disp(b.Factor*a.Value);", &files)
            .unwrap();
        assert_eq!(reply["text"], "3\n95\n", "{reply}");
    }

    #[test]
    fn preserve_negative_imaginary_zero_in_real_workspaces() {
        for src in ["A=-1;", "A=ones(128);A(72,20)=-1;", "A=-1;label='sensor';"] {
            let mut s = Session::default();
            s.run(src).unwrap();
            let bytes = s.snapshot().unwrap();
            assert_eq!(&bytes[..8], b"MFVS0004");
            let mut restored = Session::default();
            restored.restore_checkpoint(&bytes).unwrap();
            assert!(objects::needs_signed_plane(&restored.vars["A"]));
            assert_eq!(restored.snapshot().unwrap(), bytes);
        }
        let mut s = Session::default();
        s.run("A=0-1;").unwrap();
        assert_eq!(s.snapshot(), s.checkpoint());
    }
    #[test]
    fn tensor_alone_uses_a_replayable_snapshot() {
        for expr in ["reshape(1:12,2,3,2)", "reshape(1:12,2,3,2)>2"] {
            let mut s = Session::default();
            s.run(&format!("a={expr};")).unwrap();
            let bytes = s.snapshot().unwrap();
            assert_eq!(&bytes[..8], b"MFVS0004");
            let mut restored = Session::default();
            restored.restore_checkpoint(&bytes).unwrap();
            assert_eq!(restored.snapshot().unwrap(), bytes);
            restored
                .run(&format!("assert(isequal(a,{expr}));"))
                .unwrap();
        }
    }
    #[test]
    fn typed_frame_is_atomic_and_canonical() {
        let mut s = Session::default();
        s.vars.insert(
            "labels".into(),
            Data::Strings(
                1,
                3,
                vec![
                    Data::Missing,
                    Data::Text(String::new()),
                    Data::Text("<missing>".into()),
                ],
            ),
        );
        s.vars.insert("caption".into(), Data::Text("α".into()));
        s.vars.insert("num".into(), Data::scalar(3.));
        assert!(s.checkpoint().is_none());
        let bytes = s.snapshot().unwrap();
        let mut dst = Session::default();
        for n in [0, 7, 8, 11, bytes.len() - 1] {
            assert!(dst.restore_checkpoint(&bytes[..n]).is_err());
            assert!(dst.vars.is_empty());
        }
        dst.restore_checkpoint(&bytes).unwrap();
        assert_eq!(dst.snapshot().unwrap(), bytes);
        assert!(dst.restore_checkpoint(&bytes).is_err());
        assert_eq!(dst.vars["caption"].kind(), s.vars["caption"].kind());
    }
    #[test]
    fn invalid_or_excessive_text_is_refused() {
        let mut s = Session::default();
        s.vars.insert("x".into(), Data::Text("a".repeat(262145)));
        assert!(s.snapshot().is_none());
        s.vars
            .insert("x".into(), Data::Strings(1, 2, vec![Data::Missing]));
        assert!(s.snapshot().is_none());
    }
}
