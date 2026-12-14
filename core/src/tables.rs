//! Numeric interchange only. The caller owns the path and the overwrite decision.
use crate::{
    matrix::{Matrix, MAX},
    script,
    value::Data,
    Result, Session,
};
use calamine::{DataRef, Reader, Xlsx};
use std::io::{Cursor, Write};
use zip::{write::SimpleFileOptions, ZipArchive, ZipWriter};

impl Session {
    pub fn import_table(
        &mut self,
        name: &str,
        bytes: &[u8],
        excel: bool,
    ) -> Result<serde_json::Value> {
        if !script::valid_name(name) || self.vars.contains_key(name) {
            return Err("Choisissez un nouveau nom de variable valide".into());
        }
        let m = if excel {
            read_xlsx(bytes)?
        } else {
            read_csv(bytes)?
        };
        self.vars.insert(name.to_owned(), Data::Num(m));
        if let Err(e) = crate::value::check(&self.vars) {
            self.vars.remove(name);
            return Err(e);
        }
        Ok(crate::summary(&self.vars))
    }
    pub fn export_table(&self, name: &str, excel: bool) -> Result<Vec<u8>> {
        let Some(Data::Num(m)) = self.vars.get(name) else {
            return Err("Matrice numérique 2D attendue".into());
        };
        if m.complex() {
            return Err("Exportez real ou imag séparément".into());
        }
        if excel {
            return write_xlsx(m);
        }
        let mut csv = String::new();
        for r in 0..m.rows {
            for c in 0..m.cols {
                if c > 0 {
                    csv.push(',')
                }
                csv.push_str(&format!("{:?}", m.get(r, c).re))
            }
            csv.push('\n')
        }
        Ok(csv.into_bytes())
    }
}

fn read_csv(bytes: &[u8]) -> Result<Matrix> {
    let s = std::str::from_utf8(bytes)
        .map_err(|_| "CSV UTF-8 attendu")?
        .trim_start_matches('\u{feff}');
    let first = s.lines().next().unwrap_or("");
    let sep = if first.contains(';') {
        ';'
    } else if first.contains('\t') {
        '\t'
    } else {
        ','
    };
    let mut nums = vec![];
    let mut cols = 0;
    for (r, line) in s.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let start = nums.len();
        for token in line.split(sep) {
            let t = token.trim();
            let t = t
                .strip_prefix('"')
                .and_then(|v| v.strip_suffix('"'))
                .unwrap_or(t);
            let number = if t.is_empty() {
                f64::NAN
            } else if sep == ';' {
                t.replace(',', ".")
                    .parse::<f64>()
                    .map_err(|_| format!("CSV non numérique ligne {}", r + 1))?
            } else {
                t.parse::<f64>()
                    .map_err(|_| format!("CSV non numérique ligne {}", r + 1))?
            };
            if nums.len() >= MAX {
                return Err("CSV trop grand".into());
            }
            nums.push(number)
        }
        if cols == 0 {
            cols = nums.len()
        }
        if nums.len() - start != cols {
            return Err("Nombre de colonnes variable".into());
        }
    }
    if cols == 0 {
        return Err("CSV vide".into());
    }
    Matrix::new(nums.len() / cols, cols, |r, c| nums[r * cols + c])
}

fn read_xlsx(bytes: &[u8]) -> Result<Matrix> {
    let err = |e: calamine::XlsxError| e.to_string();
    let mut archive = ZipArchive::new(Cursor::new(bytes)).map_err(|e| e.to_string())?;
    if archive.len() > 2048 {
        return Err("Trop de composants XLSX".into());
    }
    let mut remaining = 64 * 1024 * 1024u64;
    for i in 0..archive.len() {
        remaining = remaining
            .checked_sub(archive.by_index_raw(i).map_err(|e| e.to_string())?.size())
            .ok_or("Classeur trop grand")?
    }
    drop(archive);
    let mut book = Xlsx::new(Cursor::new(bytes)).map_err(err)?;
    let name = book
        .sheet_names()
        .into_iter()
        .next()
        .ok_or("Aucune feuille")?;
    let mut sheet = book.worksheet_cells_reader(&name).map_err(err)?;
    let mut cells = Vec::new();
    let (mut rows, mut cols) = (0, 0);
    while let Some(cell) = sheet.next_cell().map_err(err)? {
        let (i, j) = cell.get_position();
        let (r, c) = (i as usize, j as usize);
        let x = match cell.get_value() {
            DataRef::Empty => continue,
            DataRef::Int(n) => *n as f64,
            DataRef::Float(n) => *n,
            DataRef::Bool(b) => *b as u8 as f64,
            _ => {
                return Err(format!(
                    "Valeur non numérique en ligne {}, colonne {}",
                    r + 1,
                    c + 1
                ))
            }
        };
        rows = rows.max(r + 1);
        cols = cols.max(c + 1);
        if rows > MAX / cols || cells.len() >= MAX {
            return Err("Feuille trop grande".into());
        }
        cells.push((r, c, x));
    }
    let mut m = Matrix::new(rows, cols, |_, _| f64::NAN)?;
    for (r, c, x) in cells {
        m.data[r + c * rows] = x.into()
    }
    Ok(m)
}

fn column(mut n: usize) -> String {
    let mut s = String::new();
    while n > 0 {
        n -= 1;
        s.insert(0, (b'A' + (n % 26) as u8) as char);
        n /= 26
    }
    s
}
fn write_xlsx(m: &Matrix) -> Result<Vec<u8>> {
    if m.cols > 16384 || m.data.iter().any(|v| !v.is_finite()) {
        return Err("Excel demande des valeurs finies et au plus 16 384 colonnes".into());
    }
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let opt = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let error = |e: std::io::Error| e.to_string();
    for (path, xml) in [
        (
            "[Content_Types].xml",
            r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/></Types>"#,
        ),
        (
            "_rels/.rels",
            r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#,
        ),
        (
            "xl/workbook.xml",
            r#"<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Data" sheetId="1" r:id="rId1"/></sheets></workbook>"#,
        ),
        (
            "xl/_rels/workbook.xml.rels",
            r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/></Relationships>"#,
        ),
    ] {
        zip.start_file(path, opt).map_err(|e| e.to_string())?;
        zip.write_all(xml.as_bytes()).map_err(error)?
    }
    zip.start_file("xl/worksheets/sheet1.xml", opt)
        .map_err(|e| e.to_string())?;
    write!(zip,r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><dimension ref="A1:{}{}"/><sheetData>"#,column(m.cols),m.rows).map_err(error)?;
    let labels: Vec<_> = (1..=m.cols).map(column).collect();
    for r in 0..m.rows {
        write!(zip, r#"<row r="{}">"#, r + 1).map_err(error)?;
        for (c, label) in labels.iter().enumerate() {
            write!(
                zip,
                r#"<c r="{}{}"><v>{:?}</v></c>"#,
                label,
                r + 1,
                m.get(r, c).re
            )
            .map_err(error)?
        }
        zip.write_all(b"</row>").map_err(error)?
    }
    zip.write_all(b"</sheetData></worksheet>").map_err(error)?;
    Ok(zip.finish().map_err(|e| e.to_string())?.into_inner())
}
