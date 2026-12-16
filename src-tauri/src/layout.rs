//! Styles de page sur le document ODF plat généré par Writer à partir du
//! fragment filtré. Aucune modification du document importé.
use quick_xml::{
    Reader, Writer,
    events::{BytesStart, BytesText, Event},
};
use serde::Deserialize;
use std::io;

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Layout {
    landscape: bool,
    margin: Option<u8>,
    columns: Option<u8>,
    header: String,
    footer: String,
    numbers: bool,
}

impl Layout {
    pub fn render(&self, xml: &str) -> io::Result<Vec<u8>> {
        let mm = self.margin.unwrap_or(20);
        let columns = self.columns.unwrap_or(1);
        if !(1..=3).contains(&columns)
            || !(10..=40).contains(&mm)
            || [&self.header, &self.footer].iter().any(|s| {
                s.encode_utf16().count() > 120
                    || s.chars()
                        .any(|c| c.is_control() || matches!(c, '\u{fffe}' | '\u{ffff}'))
            })
        {
            return Err(io::Error::other("Mise en page invalide."));
        }
        let margin = format!("{mm}mm");
        let (width, height, orientation) = if self.landscape {
            ("297mm", "210mm", "landscape")
        } else {
            ("210mm", "297mm", "portrait")
        };
        let props = [
            ("fo:page-width", width),
            ("fo:page-height", height),
            ("style:print-orientation", orientation),
            ("fo:margin-top", &margin),
            ("fo:margin-bottom", &margin),
            ("fo:margin-left", &margin),
            ("fo:margin-right", &margin),
        ];
        let mut reader = Reader::from_str(xml);
        reader.config_mut().expand_empty_elements = true;
        let mut out = Writer::new(Vec::new());
        let (mut page, mut master) = (false, false);
        loop {
            match reader.read_event().map_err(io::Error::other)? {
                Event::Eof => break,
                Event::Start(node) if node.name().0 == "style:page-layout-properties" => {
                    let mut tag =
                        BytesStart::new("style:page-layout-properties").with_attributes(props);
                    for attr in node.attributes() {
                        let attr = attr.map_err(io::Error::other)?;
                        if attr.key.0 != "fo:margin"
                            && !props.iter().any(|(key, _)| *key == attr.key.0)
                        {
                            tag.push_attribute(attr);
                        }
                    }
                    out.write_event(Event::Start(tag))?;
                    if columns > 1 {
                        out.write_event(Event::Empty(
                            BytesStart::new("style:columns").with_attributes([
                                ("fo:column-count", columns.to_string().as_str()),
                                ("fo:column-gap", "8mm"),
                            ]),
                        ))?;
                    }
                    page = true;
                }
                Event::Start(node) if node.name().0 == "style:master-page" => {
                    out.write_event(Event::Start(node))?;
                    band(&mut out, "style:header", &self.header, false)?;
                    band(&mut out, "style:footer", &self.footer, self.numbers)?;
                    master = true;
                }
                event => out.write_event(event)?,
            }
        }
        if !page || !master {
            return Err(io::Error::other("Styles de page Writer introuvables."));
        }
        Ok(out.into_inner())
    }
}

fn band(out: &mut Writer<Vec<u8>>, name: &str, text: &str, numbers: bool) -> io::Result<()> {
    if text.is_empty() && !numbers {
        return Ok(());
    }
    let band = BytesStart::new(name);
    let p = BytesStart::new("text:p");
    out.write_event(Event::Start(band.borrow()))?;
    out.write_event(Event::Start(p.borrow()))?;
    out.write_event(Event::Text(BytesText::new(text)))?;
    if numbers {
        if !text.is_empty() {
            out.write_event(Event::Text(BytesText::new(" · ")))?;
        }
        out.write_event(Event::Empty(
            BytesStart::new("text:page-number").with_attributes([("text:select-page", "current")]),
        ))?;
        out.write_event(Event::Text(BytesText::new(" / ")))?;
        out.write_event(Event::Empty(BytesStart::new("text:page-count")))?;
    }
    out.write_event(Event::End(p.to_end()))?;
    out.write_event(Event::End(band.to_end()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn escaped_text_and_bounded_margins() {
        let mut layout = Layout {
            margin: Some(25),
            header: "A & B <texte>".into(),
            ..Layout::default()
        };
        let xml = r#"<doc><style:page-layout-properties fo:margin-left="5cm" style:num-format="1"/><style:master-page/></doc>"#;
        let rendered = String::from_utf8(layout.render(xml).unwrap()).unwrap();
        assert!(rendered.contains("A &amp; B &lt;texte&gt;"));
        assert!(!rendered.contains("5cm") && rendered.contains("style:num-format"));
        assert_eq!(rendered.matches("25mm").count(), 4);
        assert!(!rendered.contains("style:footer"));
        assert!(layout.render("<doc/>").is_err());
        layout.margin = Some(0);
        assert!(layout.render(xml).is_err());
        layout.margin = None;
        layout.header = "x".repeat(121);
        assert!(layout.render(xml).is_err());
    }
}
