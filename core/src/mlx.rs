use crate::Result;
use quick_xml::{events::Event, Reader};
use std::io::{Cursor, Read};

pub fn extract(data: &[u8]) -> Result<String> {
    let mut archive =
        zip::ZipArchive::new(Cursor::new(data)).map_err(|_| "Archive MLX illisible")?;
    let mut part = archive
        .by_name("matlab/document.xml")
        .map_err(|_| "matlab/document.xml absent")?;
    let mut xml = String::new();
    const MAX: u64 = 8 * 1024 * 1024;
    if part.size() > MAX {
        return Err("Document MLX trop grand".into());
    }
    part.by_ref()
        .take(MAX + 1)
        .read_to_string(&mut xml)
        .map_err(|_| "Document MLX invalide")?;
    if xml.len() as u64 > MAX {
        return Err("Document MLX trop grand".into());
    }
    let mut r = Reader::from_str(&xml);
    let mut code = false;
    let mut text = false;
    let mut skip = 0;
    let mut output = String::new();
    loop {
        let event = r.read_event().map_err(|e| e.to_string())?;
        if skip > 0 {
            match event {
                Event::Start(_) => skip += 1,
                Event::End(_) => skip -= 1,
                Event::Eof => return Err("MLX incomplet".into()),
                _ => {}
            }
            continue;
        }
        match event {
            Event::Start(ref e)
                if matches!(e.local_name().as_ref(), b"AlternateContent" | b"customXml") =>
            {
                skip = 1
            }
            Event::Empty(ref e) | Event::Start(ref e) if e.local_name().as_ref() == b"pStyle" => {
                code = e
                    .attributes()
                    .flatten()
                    .any(|a| a.key.local_name().as_ref() == b"val" && a.value.as_ref() == b"code");
            }
            Event::Start(e) if e.local_name().as_ref() == b"t" => text = code,
            Event::End(e) if e.local_name().as_ref() == b"t" => text = false,
            Event::End(e) if e.local_name().as_ref() == b"p" => {
                if code {
                    output.push('\n')
                }
                code = false;
                text = false
            }
            Event::Empty(e) if code && e.local_name().as_ref() == b"br" => output.push('\n'),
            Event::Text(e) if text => output.push_str(&e.decode().map_err(|e| e.to_string())?),
            Event::CData(e) if text => output.push_str(&e.decode().map_err(|e| e.to_string())?),
            Event::GeneralRef(e) if text => {
                let name = e.decode().map_err(|e| e.to_string())?;
                output.push_str(
                    &quick_xml::escape::unescape(&format!("&{name};"))
                        .map_err(|e| e.to_string())?,
                )
            }
            Event::DocType(_) => return Err("DTD non acceptée".into()),
            Event::Eof => break,
            _ => {}
        }
    }
    if output.trim().is_empty() {
        return Err("Aucun paragraphe de code MLX reconnu".into());
    }
    Ok(output)
}
