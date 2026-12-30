//! MAT Level 4 and Level 5. Unknown array classes remain visible but are never executed.
use crate::{
    matrix::{Matrix, MAX, Z},
    script,
    value::{Data, MAX_CELLS},
    Result, Workspace,
};
use flate2::read::ZlibDecoder;
use serde_json::{json, Value};
use std::io::Read;

const LIMIT: usize = 64 * 1024 * 1024;
#[derive(Clone, Copy)]
struct Reader<'a> {
    bytes: &'a [u8],
    be: bool,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let (head, rest) = self.bytes.split_at_checked(n).ok_or("MAT tronqué")?;
        self.bytes = rest;
        Ok(head)
    }
    fn word(&mut self) -> Result<u32> {
        let b = self.take(4)?.try_into().unwrap();
        Ok(if self.be {
            u32::from_be_bytes(b)
        } else {
            u32::from_le_bytes(b)
        })
    }
    fn element(&mut self) -> Result<(u32, Reader<'a>)> {
        let tag = self.word()?;
        let (kind, n, padding) = if tag >> 16 != 0 {
            let (kind, n) = (tag & 65535, tag >> 16);
            if n > 4 {
                return Err("Petit élément MAT invalide".into());
            }
            (kind, n, 4 - n)
        } else {
            let n = self.word()?;
            (tag, n, if tag == 15 { 0 } else { (8 - n % 8) % 8 })
        };
        let bytes = self.take(n as usize)?;
        self.take(padding as usize)?;
        Ok((kind, Reader { bytes, be: self.be }))
    }
    fn numbers(self, kind: u32, n: usize) -> Result<Vec<f64>> {
        let d = self;
        let width = match kind {
            1 | 2 => 1,
            3 | 4 => 2,
            5..=7 => 4,
            9 | 12 | 13 => 8,
            _ => return Err("Stockage numérique MAT inconnu".into()),
        };
        if d.bytes.len() != n * width {
            return Err("Taille des données incohérente".into());
        }
        d.bytes
            .chunks_exact(width)
            .map(|s| {
                let mut buf = [0; 8];
                buf[..width].copy_from_slice(s);
                if self.be {
                    buf[..width].reverse()
                }
                let v = u64::from_le_bytes(buf);
                Ok(match kind {
                    1 => v as i8 as f64,
                    2 | 4 | 6 => v as f64,
                    3 => v as i16 as f64,
                    5 => v as i32 as f64,
                    7 => f32::from_bits(v as u32) as f64,
                    9 => f64::from_bits(v),
                    12 if (v as i64).unsigned_abs() <= 1 << 53 => v as i64 as f64,
                    13 if v <= 1 << 53 => v as f64,
                    _ => return Err("Entier non représentable exactement en double".into()),
                })
            })
            .collect()
    }
}

#[derive(Default)]
pub struct File {
    graphics: bool,
    pub info: Vec<Value>,
    pub vars: Workspace,
    expanded: usize,
    values: usize,
}

fn combine(re: Vec<f64>, im: Option<Vec<f64>>) -> Vec<Z> {
    re.into_iter()
        .enumerate()
        .map(|(i, x)| Z::new(x, im.as_ref().map_or(0., |y| y[i])))
        .collect()
}

fn child(parent: &mut Reader, depth: usize, budget: &mut usize, graphics: bool) -> Result<Data> {
    let (kind, mut body) = parent.element()?;
    if kind != 14 {
        return Err("Sous-matrice MAT attendue".into());
    }
    if body.bytes.is_empty() {
        return Ok(Data::Empty);
    }
    let (ft, mut flags) = body.element()?;
    let (dt, mut dims) = body.element()?;
    let (nt, _) = body.element()?;
    if ft != 6 || dt != 5 || nt != 1 || !(8..=64).contains(&dims.bytes.len()) {
        return Err("Sous-matrice 2D attendue".into());
    }
    let bits = flags.word()?;
    let mut shape = Vec::new();
    while !dims.bytes.is_empty() {
        shape.push(dims.word()? as usize)
    }
    decode(body, bits, &shape, depth + 1, budget, graphics)
}

// Read compressed columns without allocating rows * columns. Validate every
// pointer before using it as a slice bound, including in nested MAT values.
fn read_sparse(
    mut d: Reader,
    rows: usize,
    cols: usize,
    bits: u32,
    budget: &mut usize,
) -> Result<Data> {
    if rows > MAX || cols > MAX || rows.checked_mul(cols).is_none() {
        return Err("Dimensions creuses hors limites".into());
    }
    let (rt, mut ir) = d.element()?;
    let (ct, mut jc) = d.element()?;
    if rt != 5
        || ct != 5
        || jc.bytes.len() != 4 * (cols + 1)
        || !ir.bytes.len().is_multiple_of(4)
        || ir.bytes.len() / 4 > MAX
    {
        return Err("Indices MAT creux invalides".into());
    }
    let ptr = (0..=cols)
        .map(|_| jc.word().map(|x| x as usize))
        .collect::<Result<Vec<_>>>()?;
    let n = ptr[cols];
    if ptr[0] != 0 || n > ir.bytes.len() / 4 || ptr.windows(2).any(|p| p[0] > p[1]) {
        return Err("Colonnes MAT creuses invalides".into());
    }
    *budget = budget
        .checked_sub(cols + 1 + 2 * n)
        .ok_or("Budget MAT dépassé")?;
    let row = (0..n)
        .map(|_| ir.word().map(|x| x as usize))
        .collect::<Result<Vec<_>>>()?;
    if row.iter().any(|&i| i >= rows)
        || ptr
            .windows(2)
            .any(|p| row[p[0]..p[1]].windows(2).any(|r| r[0] >= r[1]))
    {
        return Err("Lignes MAT creuses invalides".into());
    }
    let logical = bits & 0x200 != 0;
    let complex = bits & 0x800 != 0;
    if logical && complex {
        return Err("Logique complexe invalide".into());
    }
    let mut read = || -> Result<Vec<f64>> {
        let (ty, values) = d.element()?;
        values.numbers(ty, n)
    };
    let re = read()?;
    let im = if complex { Some(read()?) } else { None };
    let mut val = combine(re, im);
    if logical {
        for z in &mut val {
            *z = Z::from((*z != Z::default()) as u8 as f64)
        }
    }
    let mut sparse = crate::sparse::Sparse {
        rows,
        cols,
        ptr,
        row,
        val,
        logical,
    };
    // MAT writers may retain explicit zeros. Compact in place for find and nnz.
    let mut write = 0;
    for j in 0..cols {
        let range = sparse.ptr[j]..sparse.ptr[j + 1];
        sparse.ptr[j] = write;
        for k in range {
            if sparse.val[k] != Z::default() {
                sparse.val[write] = sparse.val[k];
                sparse.row[write] = sparse.row[k];
                write += 1;
            }
        }
    }
    sparse.ptr[cols] = write;
    sparse.val.truncate(write);
    sparse.row.truncate(write);
    Ok(Data::Sparse(std::sync::Arc::new(sparse)))
}

fn decode(
    mut d: Reader,
    bits: u32,
    shape: &[usize],
    depth: usize,
    budget: &mut usize,
    graphics: bool,
) -> Result<Data> {
    let rows = shape[0];
    let cols = if shape.len() > 2 {
        if !(6..=15).contains(&(bits & 255)) {
            return Err("Seuls les tableaux numériques N-D sont pris en charge".into());
        }
        if shape.contains(&0) {
            crate::arrays::volume(&shape.iter().map(|&n| n.max(1)).collect::<Vec<_>>())?;
            shape[1..].iter().product()
        } else {
            crate::arrays::volume(shape)? / rows
        }
    } else {
        shape[1]
    };
    let class = (bits & 255) as usize;
    let complex = bits & 0x800 != 0;
    let n = rows.saturating_mul(cols);
    if class == 5 && depth <= 16 {
        return read_sparse(d, rows, cols, bits, budget);
    }
    if depth > 16 || n > MAX {
        return Err("Valeur MAT trop grande ou trop imbriquée".into());
    }
    let cost = match class {
        1 if n <= MAX_CELLS => 8 * n + 1,
        2 if n > 0 && n <= MAX_CELLS => n + 1,
        4 if rows <= 1 => 4 * n + 1,
        6..=15 => n.max(1),
        _ => return Err("Classe ou dimensions non prises en charge".into()),
    };
    *budget = budget.checked_sub(cost).ok_or("Budget MAT dépassé")?;
    match class {
        1 => Ok(Data::Cells(
            rows,
            cols,
            (0..n)
                .map(|_| child(&mut d, depth, budget, graphics))
                .collect::<Result<Vec<_>>>()?,
        )),
        2 => {
            let (lt, mut length) = d.element()?;
            let stride = length.word()? as usize;
            let (nt, names) = d.element()?;
            if lt != 5
                || nt != 1
                || !(1..=128).contains(&stride)
                || names.bytes.len() % stride != 0
                || names.bytes.len() / stride > 256
            {
                return Err("Table de champs MAT invalide".into());
            }
            let mut items = Vec::with_capacity(n);
            for _ in 0..n {
                let mut fields = Workspace::new();
                for field in names.bytes.chunks_exact(stride) {
                    *budget = budget.checked_sub(8).ok_or("Budget MAT dépassé")?;
                    let key = std::str::from_utf8(field.split(|b| *b == 0).next().unwrap())
                        .map_err(|e| e.to_string())?;
                    // FIG preview ignores callbacks, UI state and opaque application data.
                    if graphics
                        && matches!(
                            key,
                            "YNegativeDelta"
                                | "YPositiveDelta"
                                | "VData"
                                | "WData"
                                | "BinEdges"
                                | "BinCounts"
                                | "Values"
                                | "ThetaData"
                                | "RData"
                                | "LData"
                                | "UData"
                                | "Color"
                                | "LineStyle"
                                | "LineWidth"
                                | "Marker"
                                | "MarkerSize"
                                | "XScale"
                                | "YScale"
                                | "XDir"
                                | "YDir"
                                | "FaceColor"
                                | "DisplayName"
                                | "String"
                                | "XLabel"
                                | "YLabel"
                                | "ZLabel"
                                | "Title"
                        )
                    {
                        // Opaque styling data must not prevent recovery of numeric series.
                        let mut optional = d;
                        d.element()?;
                        if let Ok(value) = child(&mut optional, depth, budget, true) {
                            fields.insert(key.into(), value);
                        }
                        continue;
                    }
                    if graphics
                        && !matches!(
                            key,
                            "type"
                                | "properties"
                                | "children"
                                | "XData"
                                | "YData"
                                | "ZData"
                                | "CData"
                        )
                    {
                        d.element()?;
                        continue;
                    }
                    if !script::valid_name(key) || fields.contains_key(key) {
                        return Err("Nom de champ MAT invalide".into());
                    }
                    fields.insert(key.into(), child(&mut d, depth, budget, graphics)?);
                }
                items.push(fields);
            }
            Ok(if n == 1 {
                Data::Record(items.remove(0))
            } else {
                Data::Records(rows, cols, items)
            })
        }
        4 => {
            if n == 0 {
                return Ok(Data::Text(String::new()));
            }
            let (kind, raw) = d.element()?;
            let text = match kind {
                1 | 2 | 16 => std::str::from_utf8(raw.bytes)
                    .map_err(|e| e.to_string())?
                    .to_string(),
                3 | 4 | 17 => String::from_utf16(
                    &raw.numbers(4, n)?
                        .into_iter()
                        .map(|v| v as u16)
                        .collect::<Vec<_>>(),
                )
                .map_err(|e| e.to_string())?,
                18 => raw
                    .numbers(6, n)?
                    .into_iter()
                    .map(|v| char::from_u32(v as u32).ok_or("Code Unicode invalide"))
                    .collect::<std::result::Result<String, _>>()?,
                _ => return Err("Encodage MAT inconnu".into()),
            };
            if text.chars().count() != n && text.encode_utf16().count() != n {
                return Err("Longueur du texte incorrecte".into());
            }
            Ok(Data::Text(text))
        }
        _ => {
            let integer = crate::value::IntegerKind::from_id(class).filter(|_| bits & 0x200 == 0);
            if n == 0 {
                if let Some(k) = integer {
                    return k.wrap(Data::vacant_nd(
                        shape.to_vec(),
                        if complex { "complex double" } else { "double" },
                    )?);
                }
                if !(complex && bits & 0x200 != 0)
                    && matches!(class, 6 | 7 | 9)
                    && (class != 9 || bits & 0x200 != 0)
                {
                    return Data::vacant_nd(
                        shape.to_vec(),
                        if complex && class == 7 {
                            "complex single"
                        } else if complex {
                            "complex double"
                        } else if bits & 0x200 != 0 {
                            "logical"
                        } else if class == 7 {
                            "single"
                        } else {
                            "double"
                        },
                    );
                }
                return Err("Classe ou dimensions de la matrice vide non prises en charge".into());
            }
            let (kind, raw) = d.element()?;
            let re = raw.numbers(kind, n)?;
            let im = if complex {
                let (kind, raw) = d.element()?;
                Some(raw.numbers(kind, n)?)
            } else {
                None
            };
            let mut data = crate::matrix::Buffer::from(combine(re, im));
            if complex {
                data.mark_complex();
            }
            let v = Data::shaped(
                shape.to_vec(),
                Matrix {
                    single: bits & 0x2ff == 7,
                    logical: bits & 0x200 != 0,
                    rows,
                    cols,
                    data,
                },
            )?;
            if let Some(k) = integer {
                if !k.valid(&v) {
                    return Err("Entier MAT hors domaine".into());
                }
                Ok(Data::Integer(k, Box::new(v)))
            } else {
                Ok(v)
            }
        }
    }
}

impl File {
    fn matrix(&mut self, mut d: Reader) -> Result<()> {
        if self.info.len() >= 1024 {
            return Err("Plus de 1 024 variables MAT".into());
        }
        let (ft, mut flags) = d.element()?;
        if ft == 6 && flags.bytes.len() == 8 && flags.bytes[if flags.be { 3 } else { 0 }] == 17 {
            let (_, name) = d.element()?;
            if name.bytes.len() > 256 {
                return Err("Nom d’objet MAT invalide".into());
            }
            self.info.push(json!({"name":String::from_utf8_lossy(name.bytes),"shape":[],"class":"opaque","complex":false,"loaded":false}));
            return Ok(());
        }
        let (dt, mut dims) = d.element()?;
        let (nt, label) = d.element()?;
        if ft != 6
            || flags.bytes.len() != 8
            || dt != 5
            || !(8..=128).contains(&dims.bytes.len())
            || nt != 1
            || label.bytes.len() > 256
        {
            return Err("En-tête de matrice incorrect".into());
        }
        let name = String::from_utf8_lossy(label.bytes);
        let mut shape = Vec::new();
        while !dims.bytes.is_empty() {
            shape.push(dims.word()? as usize)
        }
        let bits = flags.word()?;
        let class = (bits & 255) as usize;
        let complex = bits & 0x800 != 0;
        let logical = bits & 0x200 != 0;
        let kind = if logical {
            "logical"
        } else {
            [
                "unknown", "cell", "struct", "object", "char", "sparse", "double", "single",
                "int8", "uint8", "int16", "uint16", "int32", "uint32", "int64", "uint64",
            ]
            .get(class)
            .copied()
            .unwrap_or("opaque")
        };
        let mut item =
            json!({"name":name,"shape":shape,"class":kind,"complex":complex,"loaded":false});
        let (rows, cols) = (shape[0], shape[1]);
        let n = rows.saturating_mul(cols);
        if shape.len() <= 16
            && (n <= MAX || class == 5)
            && self.vars.len() < 256
            && script::valid_name(&name)
        {
            let mut budget = 2 * MAX - self.values;
            match decode(d, bits, &shape, 0, &mut budget, self.graphics) {
                Ok(v) => {
                    self.values = 2 * MAX - budget;
                    item["preview"] = json!(v.display());
                    item["loaded"] = json!(true);
                    if self.vars.insert(name.to_string(), v).is_some() {
                        return Err(format!("Variable MAT ambiguë : {name}"));
                    }
                }
                Err(e) => item["reason"] = json!(e),
            }
        }
        self.info.push(item);
        Ok(())
    }
    fn elements(&mut self, mut r: Reader, compressed: bool) -> Result<()> {
        while !r.bytes.is_empty() {
            let (kind, body) = r.element()?;
            match kind {
                14 => self.matrix(body)?,
                15 if !compressed => {
                    let mut raw = vec![];
                    let mut decoder = ZlibDecoder::new(body.bytes);
                    decoder
                        .by_ref()
                        .take((LIMIT - self.expanded + 1) as u64)
                        .read_to_end(&mut raw)
                        .map_err(|_| "Compression MAT invalide")?;
                    self.expanded += raw.len();
                    if self.expanded > LIMIT
                        || raw.is_empty()
                        || decoder.total_in() != body.bytes.len() as u64
                    {
                        return Err("Bloc compressé invalide ou trop grand".into());
                    }
                    self.elements(
                        Reader {
                            bytes: &raw,
                            be: r.be,
                        },
                        true,
                    )?
                }
                _ => return Err(format!("Élément MAT non pris en charge ({kind})")),
            }
        }
        Ok(())
    }
}

fn level4(bytes: &[u8]) -> Result<File> {
    let be = bytes.starts_with(&[0, 0, 3]) || bytes.starts_with(&[0, 0, 4]);
    let mut r = Reader { bytes, be };
    let mut f = File::default();
    if bytes.len() < 20 {
        return Err("En-tête MAT absent".into());
    }
    while !r.bytes.is_empty() {
        let mopt = r.word()?;
        let rows = r.word()? as usize;
        let cols = r.word()? as usize;
        let imag = r.word()?;
        let length = r.word()? as usize;
        let class = mopt % 10;
        if mopt / 100 != if be { 10 } else { 0 }
            || class > 2
            || imag > 1
            || !(1..=256).contains(&length)
            || f.info.len() >= 1024
        {
            return Err("En-tête MAT v4 inconnu ou invalide".into());
        }
        let (kind, width, label) = match (mopt / 10) % 10 {
            0 => (9, 8, "double"),
            1 => (7, 4, "single"),
            2 => (5, 4, "int32"),
            3 => (3, 2, "int16"),
            4 => (4, 2, "uint16"),
            5 => (2, 1, "uint8"),
            _ => return Err("Précision MAT v4 inconnue".into()),
        };
        let raw = r.take(length)?;
        let name = String::from_utf8_lossy(raw.strip_suffix(&[0]).ok_or("Nom MAT v4 invalide")?);
        let n = rows.saturating_mul(cols);
        let size = n.saturating_mul(width);
        let body = Reader {
            bytes: r.take(size)?,
            be,
        };
        let imaginary = if imag == 1 {
            Some(Reader {
                bytes: r.take(size)?,
                be,
            })
        } else {
            None
        };
        let label = match class {
            1 => "char",
            2 => "sparse",
            _ => label,
        };
        let shape = if class == 2 { vec![] } else { vec![rows, cols] };
        let mut item = json!({"name":name,"shape":shape,"class":label,"complex":imag==1||class==2&&cols==4,"loaded":false});
        if class == 0
            && (1..=MAX).contains(&n)
            && f.values + n <= 2 * MAX
            && f.vars.len() < 256
            && script::valid_name(&name)
        {
            let m = Matrix {
                single: label == "single",
                logical: false,
                rows,
                cols,
                data: combine(
                    body.numbers(kind, n)?,
                    imaginary.map(|part| part.numbers(kind, n)).transpose()?,
                )
                .into(),
            };
            item["preview"] = json!(m.display());
            item["loaded"] = json!(true);
            if f.vars.insert(name.to_string(), Data::Num(m)).is_some() {
                return Err("Nom MAT v4 dupliqué".into());
            }
            f.values += n;
        }
        f.info.push(item);
    }
    Ok(f)
}

// HDF5 tuple decoding expects fields named "0" and "1". MATLAB uses
// "real" and "imag", possibly with padding. Decode the declared offsets.
fn hdf_complex(ds: &hdf5_pure::Dataset, dt: &hdf5_pure::Datatype) -> Result<Vec<Z>> {
    use hdf5_pure::{CompoundField, Datatype};
    let Datatype::Compound { size, members, .. } = dt else {
        return Err("Format complexe invalide".into());
    };
    if *size == 0 || members.len() != 2 {
        return Err("Taille complexe invalide".into());
    }
    let bytes = ds.read_raw().map_err(|e| e.to_string())?;
    if bytes.len() % (*size as usize) != 0 {
        return Err("Enregistrement tronqué".into());
    }
    bytes
        .chunks_exact(*size as usize)
        .map(|row| {
            let field = |i: usize| -> Result<f64> {
                let member = &members[i];
                let offset = usize::try_from(member.byte_offset).map_err(|e| e.to_string())?;
                let width = member.datatype.type_size() as usize;
                let data = row
                    .get(offset..offset.saturating_add(width))
                    .ok_or("Position de champ invalide")?;
                match width {
                    8 => f64::decode_field(&member.datatype, data),
                    4 => f32::decode_field(&member.datatype, data).map(f64::from),
                    _ => return Err("Précision complexe inconnue".into()),
                }
                .map_err(|e| e.to_string())
            };
            Ok(Z::new(field(0)?, field(1)?))
        })
        .collect()
}

// MATLAB reverses the dimensions in HDF5 so the payload stays column-major.
// Read only root datasets with an explicit MATLAB_class, never infer from a filename.
fn level73(bytes: &[u8]) -> Result<File> {
    use hdf5_pure::{Datatype, File as Hdf};
    let root = Hdf::from_bytes(bytes.to_vec())
        .map_err(|e| e.to_string())?
        .root();
    let groups = root.groups().map_err(|e| e.to_string())?;
    let sets = root.iter_datasets().map_err(|e| e.to_string())?;
    if groups.len() + sets.len() > 1024 {
        return Err("Trop de variables".into());
    }
    let mut f = File::default();
    for name in groups.into_iter().filter(|n| !n.starts_with('#')) {
        f.info
            .push(json!({"name":name,"class":"group","shape":[],"complex":false,"loaded":false}));
    }
    for (name, ds) in sets {
        if name.starts_with('#') {
            continue;
        }
        let attrs = ds.attrs().map_err(|e| e.to_string())?;
        let kind = attrs
            .get("MATLAB_class")
            .and_then(|a| a.as_str())
            .unwrap_or("unknown");
        let mut shape = ds.shape().map_err(|e| e.to_string())?;
        shape.reverse();
        let dt = ds.datatype().map_err(|e| e.to_string())?;
        let complex = matches!(&dt,Datatype::Compound{members,..} if members.len()==2 && members[0].name=="real" && members[1].name=="imag" && members.iter().all(|m|matches!(m.datatype,Datatype::FloatingPoint(_))));
        let supported = if complex {
            matches!(kind, "single" | "double") && dt.type_size() <= 16
        } else {
            matches!(dt, Datatype::FixedPoint(_) | Datatype::FloatingPoint(_))
                && dt.type_size() <= 8
        };
        let mut item =
            json!({"name":name,"class":kind,"shape":shape,"complex":complex,"loaded":false});
        if let [r, c] = shape[..] {
            let n = r.saturating_mul(c);
            if matches!(
                kind,
                "double"
                    | "single"
                    | "logical"
                    | "uint8"
                    | "int8"
                    | "int16"
                    | "uint16"
                    | "int32"
                    | "uint32"
            ) && supported
                && !attrs.contains_key("MATLAB_empty")
                && script::valid_name(&name)
                && (1..=MAX as u64).contains(&n)
                && f.vars.len() < 256
                && f.values + n as usize <= 2 * MAX
            {
                let values = if complex {
                    hdf_complex(&ds, &dt)
                } else {
                    ds.read_f64()
                        .map(|v| combine(v, None))
                        .map_err(|e| e.to_string())
                };
                let data = match values {
                    Ok(v) => v,
                    Err(e) => {
                        item["reason"] = json!(format!("Lecture HDF5 non disponible : {e}"));
                        f.info.push(item);
                        continue;
                    }
                };
                if data.len() != n as usize {
                    return Err("Dimensions HDF5 incompatibles".into());
                }
                let m = Matrix {
                    single: kind == "single",
                    logical: kind == "logical",
                    rows: r as usize,
                    cols: c as usize,
                    data: data.into(),
                };
                item["preview"] = json!(m.display());
                item["loaded"] = json!(true);
                f.vars.insert(name, Data::Num(m));
                f.values += n as usize;
            }
        }
        f.info.push(item);
    }
    Ok(f)
}

pub fn read(bytes: &[u8]) -> Result<File> {
    read_mode(bytes, false)
}
pub fn read_mode(bytes: &[u8], graphics: bool) -> Result<File> {
    if bytes.starts_with(b"MATLAB 7.3")
        || bytes.starts_with(b"\x89HDF")
        || bytes.get(512..520) == Some(b"\x89HDF\r\n\x1a\n")
    {
        return level73(bytes).map_err(|e| format!("MAT v7.3 / HDF5 : {e}"));
    }
    let be = match bytes.get(126..128) {
        Some(b"IM") => false,
        Some(b"MI") => true,
        _ => return level4(bytes),
    };
    let mut f = File {
        graphics,
        ..Default::default()
    };
    f.elements(
        Reader {
            bytes: &bytes[128..],
            be,
        },
        false,
    )?;
    Ok(f)
}

fn emit(out: &mut Vec<u8>, kind: u32, data: &[u8]) {
    out.extend(kind.to_le_bytes());
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(data);
    out.resize(out.len().next_multiple_of(8), 0);
}
pub fn write(vars: &Workspace) -> Result<Vec<u8>> {
    let mut out = b"MATLAB 5.0 MAT-file, written by mfv-core".to_vec();
    out.resize(116, b' ');
    out.resize(124, 0);
    out.extend(b"\0\x01IM");
    for (name, v) in vars {
        write_value(&mut out, name, v)?
    }
    Ok(out)
}

fn write_value(out: &mut Vec<u8>, name: &str, v: &Data) -> Result<()> {
    let dims = v.dims();
    let class: u64 = match v {
        Data::Sparse(s) => {
            5 | ((s.val.len().max(1) as u64) << 32)
                | if s.logical {
                    0x200
                } else if s.val.iter().any(|v| v.im != 0.) {
                    0x800
                } else {
                    0
                }
        }
        Data::Integer(k, v) => {
            *k as u64
                | if v.kind().starts_with("complex") {
                    0x800
                } else {
                    0
                }
        }
        Data::Vacant(..) if v.kind() == "complex single" => 7 | 0x800,
        Data::Vacant(..) if v.kind() == "complex double" => 6 | 0x800,
        Data::Vacant(..) if v.kind() == "single" => 7,
        Data::Vacant(..) if v.kind() == "logical" => 9 | 0x200,
        Data::Cells(..) => 1,
        Data::Records(..) | Data::Record(_) => 2,
        Data::Text(_) => 4,
        Data::Tensor(_, m) | Data::Num(m) if m.logical => 9 | 0x200,
        Data::Tensor(_, m) | Data::Num(m) if m.single => 7 | if m.complex() { 0x800 } else { 0 },
        Data::Tensor(_, m) | Data::Num(m) if m.complex() => 6 | 0x800,
        _ => 6,
    };
    let mut body = vec![];
    emit(&mut body, 6, &class.to_le_bytes());
    emit(
        &mut body,
        5,
        &dims
            .iter()
            .flat_map(|&n| (n as u32).to_le_bytes())
            .collect::<Vec<_>>(),
    );
    emit(&mut body, 1, name.as_bytes());
    match v {
        Data::Sparse(s) => {
            for indices in [&s.row, &s.ptr] {
                emit(
                    &mut body,
                    5,
                    &indices
                        .iter()
                        .flat_map(|&i| (i as u32).to_le_bytes())
                        .collect::<Vec<_>>(),
                )
            }
            if s.logical {
                emit(&mut body, 2, &vec![1; s.val.len()]);
            } else {
                emit(
                    &mut body,
                    9,
                    &s.val
                        .iter()
                        .flat_map(|z| z.re.to_le_bytes())
                        .collect::<Vec<_>>(),
                );
                if class & 0x800 != 0 {
                    emit(
                        &mut body,
                        9,
                        &s.val
                            .iter()
                            .flat_map(|z| z.im.to_le_bytes())
                            .collect::<Vec<_>>(),
                    )
                }
            }
        }
        Data::Tensor(_, m) | Data::Num(m) if m.logical => emit(
            &mut body,
            2,
            &m.data
                .iter()
                .map(|x| (x.re != 0.) as u8)
                .collect::<Vec<_>>(),
        ),
        Data::Tensor(_, m) | Data::Num(m) if m.single => {
            for imaginary in [false, true] {
                if imaginary && class & 0x800 == 0 {
                    break;
                }
                let plane: Vec<_> = m
                    .data
                    .iter()
                    .flat_map(|z| {
                        let x = if imaginary { z.im } else { z.re };
                        (x as f32).to_le_bytes()
                    })
                    .collect();
                emit(&mut body, 7, &plane);
            }
        }
        Data::Tensor(_, m) | Data::Num(m) => {
            emit(
                &mut body,
                9,
                &m.data
                    .iter()
                    .flat_map(|x| x.re.to_le_bytes())
                    .collect::<Vec<_>>(),
            );
            if class & 0x800 != 0 {
                emit(
                    &mut body,
                    9,
                    &m.data
                        .iter()
                        .flat_map(|x| x.im.to_le_bytes())
                        .collect::<Vec<_>>(),
                )
            }
        }
        Data::Text(t) => emit(&mut body, 16, t.as_bytes()),
        Data::Cells(_, _, cells) => {
            for item in cells {
                write_value(&mut body, "", item)?
            }
        }
        Data::Records(..) | Data::Record(_) => {
            let records = match v {
                Data::Record(rec) => std::slice::from_ref(rec),
                Data::Records(_, _, rows) => rows.as_slice(),
                _ => unreachable!(),
            };
            let fields = &records[0];
            let width = 1 + fields.keys().map(String::len).max().unwrap_or(0);
            emit(&mut body, 5, &(width as u32).to_le_bytes());
            let mut names = vec![0; fields.len() * width];
            for (slot, key) in names.chunks_exact_mut(width).zip(fields.keys()) {
                slot[..key.len()].copy_from_slice(key.as_bytes())
            }
            emit(&mut body, 1, &names);
            for rec in records {
                if !rec.keys().eq(fields.keys()) {
                    return Err("Champs incompatibles".into());
                }
                for item in rec.values() {
                    write_value(&mut body, "", item)?
                }
            }
        }
        Data::Object(..) | Data::Reference(..) | Data::Objects(..) => {
            return Err(
                "Export MAT des objets de classe indisponible. Retirez la variable avec clear nom."
                    .into(),
            )
        }
        Data::Missing => return Err("Export MAT de missing non pris en charge".into()),
        Data::Strings(..) => {
            return Err(
                "Export MAT de string non pris en charge. Convertissez avec cellstr ou char."
                    .into(),
            )
        }
        Data::Handle(_) => {
            return Err(
                "Export MAT des fonctions non pris en charge. Retirez la variable avec clear nom."
                    .into(),
            )
        }
        Data::Integer(k, v) => {
            let values: &[crate::matrix::Z] = match v.as_ref() {
                Data::Num(m) | Data::Tensor(_, m) => &m.data,
                _ => &[],
            };
            let width = k.width();
            let mut plane = Vec::with_capacity(width * values.len());
            for im in [false, true] {
                if im && class & 0x800 == 0 {
                    break;
                }
                plane.clear();
                for z in values {
                    let n = if im { z.im } else { z.re };
                    plane.extend_from_slice(&(n as i64).to_le_bytes()[..width]);
                }
                emit(&mut body, *k as u32 - 7, &plane);
            }
        }
        Data::Vacant(..) => {
            let plane = match class & 255 {
                7 => 7,
                9 => 2,
                _ => 9,
            };
            emit(&mut body, plane, &[]);
            if class & 0x800 != 0 {
                emit(&mut body, plane, &[]);
            }
        }
        Data::Empty | Data::EmptyRow => emit(&mut body, 9, &[]),
    }
    emit(out, 14, &body);
    Ok(())
}
