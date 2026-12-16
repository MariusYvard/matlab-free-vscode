//! Write a data-only OPC package from a canonical editor MDL. Never carry
//! over opaque parts, scripts or callbacks from foreign archives.
use super::{diagram, BTreeMap, Result, Value};
use std::io::{Cursor, Write};
use zip::{write::SimpleFileOptions, ZipWriter};
type Package = ZipWriter<Cursor<Vec<u8>>>;
fn part(zip: &mut Package, name: &str, text: &str) -> Result<()> {
    zip.start_file(name, SimpleFileOptions::default())
        .map_err(|e| e.to_string())?;
    write!(zip, "<?xml version=\"1.0\" encoding=\"UTF-8\"?>{text}").map_err(|e| e.to_string())
}
fn rels(rows: &[(String, String)], kind: &str) -> String {
    let mut xml = String::from(
        r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">"#,
    );
    for (id, file) in rows {
        xml += &format!(
            r#"<Relationship Id="{id}" Target="{file}" Type="http://schemas.mathworks.com/simulink/2010/relationships/{kind}"/>"#
        )
    }
    xml + "</Relationships>"
}
fn esc(s: &str) -> String {
    quick_xml::escape::escape(s).into_owned()
}
pub fn save_slx(src: &[u8]) -> Result<Vec<u8>> {
    if src.len() > 256 * 1024 || !src.starts_with(b"Model {\n  Name \"MATLABFreeDiagram\"\n") {
        return Err("Export réservé aux diagrammes de l’éditeur".into());
    }
    let report = diagram(src)?;
    let systems = report["systems"].as_array().ok_or("Diagramme absent")?;
    let mut zip = Package::new(Cursor::new(Vec::new()));
    part(
        &mut zip,
        "[Content_Types].xml",
        r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="xml" ContentType="application/vnd.mathworks.simulink.mdl+xml"/><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/></Types>"#,
    )?;
    part(
        &mut zip,
        "_rels/.rels",
        &rels(
            &[("blockDiagram".into(), "simulink/blockdiagram.xml".into())],
            "blockDiagram",
        ),
    )?;
    part(
        &mut zip,
        "simulink/blockdiagram.xml",
        r#"<ModelInformation Version="1.0"><Model><P Name="SaveDefaultBlockParams">off</P><System Ref="system_root"/></Model></ModelInformation>"#,
    )?;
    part(
        &mut zip,
        "simulink/_rels/blockdiagram.xml.rels",
        &rels(
            &[("system_root".into(), "systems/system_root.xml".into())],
            "system",
        ),
    )?;
    let mut files = BTreeMap::new();
    files.insert(
        systems[0]["name"].as_str().ok_or("Système sans nom")?,
        "system_root".to_string(),
    );
    let mut sid = 0;
    for sys in systems {
        let file = files
            .get(sys["name"].as_str().unwrap_or(""))
            .ok_or("Hiérarchie incomplète")?
            .clone();
        let mut refs = vec![];
        let mut ids = BTreeMap::new();
        let mut body = String::new();
        for b in sys["blocks"].as_array().ok_or("Blocs absents")? {
            sid += 1;
            let name = b["name"].as_str().ok_or("Nom absent")?;
            if ids.insert(name, sid).is_some() {
                return Err("Nom dupliqué".into());
            }
            let kind = b["type"].as_str().ok_or("Bloc inconnu")?;
            let pos = b["pos"]
                .as_array()
                .ok_or("Position absente")?
                .iter()
                .map(|x| format!("{:.0}", x.as_f64().unwrap_or(0.)))
                .collect::<Vec<_>>()
                .join(", ");
            body += &format!(
                r#"<Block BlockType="{}" Name="{}" SID="{sid}"><P Name="Position">[{pos}]</P>"#,
                esc(kind),
                esc(name)
            );
            for (key, value) in b["params"].as_object().ok_or("Paramètres absents")? {
                body += &format!(
                    r#"<P Name="{}">{}</P>"#,
                    esc(key),
                    esc(value.as_str().ok_or("Paramètre invalide")?)
                );
            }
            if kind == "SubSystem" {
                let target = b["ref"].as_str().ok_or("Sous-système vide")?;
                let tag = format!("system_{sid}");
                if files.insert(target, tag.clone()).is_some() {
                    return Err("Sous-système dupliqué".into());
                }
                refs.push((tag.clone(), format!("{tag}.xml")));
                body += &format!(r#"<System Ref="{tag}"/>"#)
            }
            body += "</Block>";
        }
        let pin = |v: &Value, key: &str| -> Result<String> {
            if key == "in:" {
                if let Some((name, mode @ ("enable" | "trigger"))) =
                    v.as_str().and_then(|p| p.rsplit_once("#in:"))
                {
                    return Ok(format!(
                        "{}#{mode}:1",
                        ids.get(name).ok_or("Commande inconnue")?
                    ));
                }
            }
            let (id, number) = crate::simulation::endpoint(v.as_str().ok_or("Port absent")?, key)?;
            Ok(format!(
                "{}#{key}{}",
                ids.get(id).ok_or("Port inconnu")?,
                number + 1
            ))
        };
        let mut groups = BTreeMap::<String, Vec<String>>::new();
        let mut order = vec![];
        for link in sys["links"].as_array().ok_or("Fils absents")? {
            let src = pin(&link["from"], "out:")?;
            if !groups.contains_key(&src) {
                order.push(src.clone())
            }
            groups
                .entry(src)
                .or_default()
                .push(pin(&link["to"], "in:")?);
        }
        for src in order {
            body += &format!(r#"<Line><P Name="Src">{src}</P>"#);
            let dest = &groups[&src];
            for dst in dest {
                let target = format!(r#"<P Name="Dst">{dst}</P>"#);
                if dest.len() > 1 {
                    body += &format!("<Branch>{target}</Branch>")
                } else {
                    body += &target
                }
            }
            body += "</Line>";
        }
        part(
            &mut zip,
            &format!("simulink/systems/{file}.xml"),
            &format!(r#"<System><P Name="SIDHighWatermark">{sid}</P>{body}</System>"#),
        )?;
        if !refs.is_empty() {
            part(
                &mut zip,
                &format!("simulink/systems/_rels/{file}.xml.rels"),
                &rels(&refs, "system"),
            )?
        }
    }
    if files.len() != systems.len() {
        return Err("Sous-système manquant".into());
    }
    let bytes = zip.finish().map_err(|e| e.to_string())?.into_inner();
    let copy = diagram(&bytes)?;
    if copy["systems"][0]["expansionError"].is_string() {
        return Err("Réouverture SLX impossible".into());
    }
    Ok(bytes)
}
