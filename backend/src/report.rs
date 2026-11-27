use std::{collections::HashSet, net::Ipv4Addr};

use genpdf::{
    Document, Element, Position, SimplePageDecorator,
    elements::{Break, CellDecorator, LinearLayout, PageBreak, Paragraph, TableLayout},
    error::Error,
    fonts, render,
    style::{Color, Style},
};

use crate::models::PacketInfo;

const INK: Color = Color::Rgb(21, 39, 55);
const MUTED: Color = Color::Rgb(71, 91, 110);
const TEAL: Color = Color::Rgb(0, 100, 94);
const RULE: Color = Color::Rgb(207, 220, 229);
const PACKETS_PER_PAGE: usize = 8;

struct RowRules {
    header: bool,
}

impl CellDecorator for RowRules {
    fn decorate_cell(
        &mut self,
        _column: usize,
        row: usize,
        _has_more: bool,
        area: render::Area<'_>,
        _style: Style,
    ) {
        let size = area.size();
        let rule = Style::new().with_color(if self.header && row == 0 { TEAL } else { RULE });
        area.draw_line(
            vec![
                Position::new(0, size.height),
                Position::new(size.width, size.height),
            ],
            rule,
        );
    }
}

fn text(value: impl Into<String>, size: u8, color: Color) -> impl Element {
    Paragraph::new(value.into()).styled(
        Style::new()
            .with_font_size(size)
            .with_color(color)
            .with_line_spacing(1.24),
    )
}

fn title(value: impl Into<String>, size: u8, color: Color) -> impl Element {
    Paragraph::new(value.into()).styled(
        Style::new()
            .with_font_size(size)
            .with_color(color)
            .with_line_spacing(1.24)
            .bold(),
    )
}

fn address(value: &str) -> String {
    value
        .parse::<Ipv4Addr>()
        .map_or_else(|_| "-".to_owned(), |ip| ip.to_string())
}

fn endpoint(ip: Option<&str>, port: Option<u16>) -> String {
    match (ip, port) {
        (Some(ip), Some(port)) => format!("{}:{port}", address(ip)),
        (Some(ip), None) => address(ip),
        (None, _) => "-".to_owned(),
    }
}

fn packet_table(packets: &[PacketInfo], start: usize) -> Result<TableLayout, Error> {
    let mut table = TableLayout::new(vec![13, 44, 44, 23, 29, 29]);
    table.set_cell_decorator(RowRules { header: true });
    let mut row = table.row();
    for heading in [
        "No.",
        "Source",
        "Destination",
        "Protocol",
        "Bytes",
        "App ID",
    ] {
        row.push_element(title(heading, 9, TEAL).padded((2.0, 1.5)));
    }
    row.push()?;

    for (index, packet) in packets.iter().enumerate() {
        let ip = packet.ip.as_ref();
        let tcp = packet.transport.as_ref();
        let protocol = match ip.map(|ip| ip.protocol) {
            Some(6) => "TCP".to_owned(),
            Some(17) => "UDP".to_owned(),
            Some(1) => "ICMP".to_owned(),
            Some(protocol) => protocol.to_string(),
            None => "-".to_owned(),
        };
        let mut row = table.row();
        for (column, value) in [
            (start + index + 1).to_string(),
            endpoint(ip.map(|ip| ip.src.as_str()), tcp.map(|tcp| tcp.src_port)),
            endpoint(ip.map(|ip| ip.dst.as_str()), tcp.map(|tcp| tcp.dst_port)),
            protocol,
            packet
                .packet_size
                .map_or_else(|| "-".to_owned(), |size| size.to_string()),
            if packet.http.is_some() {
                "Present".into()
            } else {
                "-".into()
            },
        ]
        .into_iter()
        .enumerate()
        {
            row.push_element(
                text(
                    value,
                    9,
                    if column == 5 && packet.http.is_some() {
                        TEAL
                    } else {
                        INK
                    },
                )
                .padded((2.0, 1.5)),
            );
        }
        row.push()?;
    }
    Ok(table)
}

fn mac(value: &str) -> &str {
    if value.len() == 17
        && value.bytes().enumerate().all(|(index, byte)| {
            if index % 3 == 2 {
                byte == b':'
            } else {
                byte.is_ascii_hexdigit()
            }
        })
    {
        value
    } else {
        "-"
    }
}

fn header_table(packets: &[PacketInfo], start: usize) -> Result<TableLayout, Error> {
    let mut table = TableLayout::new(vec![12, 38, 38, 22, 26, 26, 20]);
    table.set_cell_decorator(RowRules { header: true });
    let mut row = table.row();
    for heading in [
        "No.",
        "Source MAC",
        "Destination MAC",
        "EtherType",
        "Sequence",
        "ACK",
        "TCP flags",
    ] {
        row.push_element(title(heading, 9, TEAL).padded((2.0, 1.5)));
    }
    row.push()?;

    for (index, packet) in packets.iter().enumerate() {
        let ethernet = packet.data_link.as_ref();
        let tcp = packet.transport.as_ref();
        let mut row = table.row();
        for value in [
            (start + index + 1).to_string(),
            ethernet.map_or("-", |frame| mac(&frame.src_mac)).to_owned(),
            ethernet.map_or("-", |frame| mac(&frame.dst_mac)).to_owned(),
            ethernet.map_or_else(
                || "-".to_owned(),
                |frame| format!("0x{:04X}", frame.ethertype),
            ),
            tcp.map_or_else(|| "-".to_owned(), |header| header.seq.to_string()),
            tcp.map_or_else(|| "-".to_owned(), |header| header.ack.to_string()),
            tcp.map_or_else(
                || "-".to_owned(),
                |header| format!("0x{:02X}", header.flags),
            ),
        ] {
            row.push_element(text(value, 9, INK).padded((2.0, 1.5)));
        }
        row.push()?;
    }
    Ok(table)
}

pub fn generate_pdf_report(packets: &[PacketInfo]) -> Result<Vec<u8>, Error> {
    let font = fonts::from_files("src/assets/fonts", "DejaVuSans", None)?;
    let mut document = Document::new(font);
    document.set_title("Packet Capture Report");
    document.set_font_size(10);
    let mut pages = SimplePageDecorator::new();
    pages.set_margins((16, 14));
    pages.set_header(|page| {
        let mut header = LinearLayout::vertical();
        header.push(title(
            format!("DIGITAL FORENSICS   /   PACKET CAPTURE   /   PAGE {page:02}"),
            9,
            TEAL,
        ));
        header.push(Break::new(2.2));
        header
    });
    document.set_page_decorator(pages);

    document.push(title("Packet Capture Report", 26, INK));
    document.push(Break::new(2.0));
    document.push(text(
        "Packet lengths, endpoints and findings for the exported selection.",
        10,
        MUTED,
    ));
    document.push(Break::new(1.3));

    let bytes: u64 = packets
        .iter()
        .filter_map(|packet| packet.packet_size)
        .map(u64::from)
        .sum();
    let endpoints: HashSet<_> = packets
        .iter()
        .filter_map(|packet| packet.ip.as_ref())
        .flat_map(|ip| [&ip.src, &ip.dst])
        .collect();
    let app_ids = packets
        .iter()
        .filter(|packet| packet.http.is_some())
        .count();
    let mut summary = TableLayout::new(vec![1, 1, 1, 1]);
    summary.set_cell_decorator(RowRules { header: false });
    let mut row = summary.row();
    for (label, count) in [
        ("PACKETS", packets.len().to_string()),
        ("TOTAL BYTES", bytes.to_string()),
        ("IP ENDPOINTS", endpoints.len().to_string()),
        ("APP ID MATCHES", app_ids.to_string()),
    ] {
        let mut metric = LinearLayout::vertical();
        metric.push(title(count, 17, INK));
        metric.push(Break::new(1.4));
        metric.push(title(label, 8, TEAL));
        row.push_element(metric.padded((2.2, 1.5)));
    }
    row.push()?;
    document.push(summary);
    document.push(Break::new(0.8));
    document.push(text(
        "App ID findings record presence only. Raw payloads and App ID values are omitted.",
        9,
        MUTED,
    ));
    document.push(Break::new(1.5));

    if packets.is_empty() {
        document.push(text("No packets in this selection.", 11, INK));
    }
    for (page, chunk) in packets.chunks(PACKETS_PER_PAGE).enumerate() {
        let start = page * PACKETS_PER_PAGE;
        if page != 0 {
            document.push(PageBreak::new());
        }
        document.push(title("Packet inventory", 15, INK));
        document.push(Break::new(1.4));
        document.push(text(
            format!(
                "Packets {}–{} of {}",
                start + 1,
                start + chunk.len(),
                packets.len()
            ),
            9,
            MUTED,
        ));
        document.push(Break::new(0.65));
        document.push(packet_table(chunk, start)?);
        document.push(Break::new(1.0));
        document.push(title("Ethernet and TCP headers", 13, INK));
        document.push(Break::new(1.0));
        document.push(header_table(chunk, start)?);
    }

    let mut buffer = Vec::new();
    document.render(&mut buffer)?;
    Ok(buffer)
}
