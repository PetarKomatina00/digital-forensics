use axum::{
    Router,
    extract::DefaultBodyLimit,
    routing::{get, post},
};
use pcap::{Capture, Linktype, Packet};
use std::path::Path;

use crate::{
    constants, endpoints,
    models::{
        DataLinkFrame, Datagram, ErrorResponse, IpPacketV4, PacketFilter, PacketInfo, WeatherAppId,
    },
    utility::{convert_8_to_16, convert_8_to_32, ip_addr_to_string, mac_to_string},
};

fn decode_packet(packet: &Packet<'_>) -> PacketInfo {
    let mut info = PacketInfo {
        packet_size: Some(packet.header.len),
        ..Default::default()
    };
    let Some(ethernet) = packet.get(..14) else {
        return info;
    };
    let ethertype = convert_8_to_16(&ethernet[12..14]);
    info.data_link = Some(DataLinkFrame {
        dst_mac: mac_to_string(&ethernet[..6]),
        src_mac: mac_to_string(&ethernet[6..12]),
        ethertype,
    });

    let Some(ip) = packet
        .get(14..34)
        .filter(|ip| ethertype == 0x0800 && ip[0] >> 4 == 4)
    else {
        return info;
    };
    let header_words = ip[0] & 0x0F;
    let header_len = usize::from(header_words) * 4;
    let total_len = convert_8_to_16(&ip[2..4]);
    if header_len < 20 || header_len > usize::from(total_len) || packet.len() < 14 + header_len {
        return info;
    }

    info.ip = Some(IpPacketV4 {
        src: ip_addr_to_string(&ip[12..16]),
        dst: ip_addr_to_string(&ip[16..20]),
        protocol: ip[9],
        ttl: ip[8],
        header_len: header_words,
        total_len,
    });
    let fragment_offset = convert_8_to_16(&ip[6..8]) & 0x1FFF;
    if ip[9] != 6 || fragment_offset != 0 {
        return info;
    }
    let ip_end = (14 + usize::from(total_len)).min(packet.len());
    let tcp = &packet[14 + header_len..ip_end];
    if tcp.len() < 20 {
        return info;
    }
    let tcp_header_words = tcp[12] >> 4;
    let tcp_header_len = usize::from(tcp_header_words) * 4;
    if !(20..=tcp.len()).contains(&tcp_header_len) {
        return info;
    }
    let payload = std::str::from_utf8(&tcp[tcp_header_len..])
        .ok()
        .filter(|text| !text.is_empty());
    info.transport = Some(Datagram {
        src_port: convert_8_to_16(&tcp[0..2]),
        dst_port: convert_8_to_16(&tcp[2..4]),
        seq: convert_8_to_32(&tcp[4..8]),
        ack: convert_8_to_32(&tcp[8..12]),
        flags: convert_8_to_16(&tcp[12..14]) & 0x0FFF,
        header_len: tcp_header_words,
        payload: payload.map(str::to_owned),
    });
    info.http = payload.and_then(weather_app_id);
    info
}

fn weather_app_id(payload: &str) -> Option<WeatherAppId> {
    let mut request = payload.lines().next()?.split_whitespace();
    let method = request.next()?;
    let target = request.next()?;
    if !matches!(
        method,
        "GET" | "POST" | "PUT" | "PATCH" | "HEAD" | "DELETE" | "OPTIONS"
    ) || !request.next()?.starts_with("HTTP/")
    {
        return None;
    }
    let (_, query) = target.split_once('?')?;
    query.split('&').find_map(|part| {
        let id = part.strip_prefix("appid=")?;
        (!id.is_empty()).then(|| WeatherAppId {
            app_id: id.to_owned(),
        })
    })
}

pub fn load_pcap_packets(path: impl AsRef<Path>) -> Result<Vec<PacketInfo>, ErrorResponse> {
    let mut capture = Capture::from_file(path).map_err(capture_error)?;
    if capture.get_datalink() != Linktype::ETHERNET {
        return Err(ErrorResponse {
            code: "Unsupported capture".into(),
            error: "An Ethernet capture is required".into(),
        });
    }
    let mut packets = Vec::new();
    loop {
        match capture.next_packet() {
            Ok(packet) => packets.push(decode_packet(&packet)),
            Err(pcap::Error::NoMorePackets) => return Ok(packets),
            Err(error) => return Err(capture_error(error)),
        }
    }
}

fn capture_error(error: pcap::Error) -> ErrorResponse {
    ErrorResponse {
        code: constants::PCAP_FILE_ERR_CODE.into(),
        error: error.to_string(),
    }
}

pub fn filter_packets(packets: Vec<PacketInfo>, filter: &PacketFilter) -> Vec<PacketInfo> {
    packets
        .into_iter()
        .filter(|packet| {
            filter
                .src_ip
                .as_ref()
                .is_none_or(|src| packet.ip.as_ref().is_some_and(|ip| &ip.src == src))
                && filter
                    .dst_ip
                    .as_ref()
                    .is_none_or(|dst| packet.ip.as_ref().is_some_and(|ip| &ip.dst == dst))
                && filter.src_port.is_none_or(|src| {
                    packet
                        .transport
                        .as_ref()
                        .is_some_and(|tcp| tcp.src_port == src)
                })
                && filter.dst_port.is_none_or(|dst| {
                    packet
                        .transport
                        .as_ref()
                        .is_some_and(|tcp| tcp.dst_port == dst)
                })
        })
        .collect()
}

pub fn router() -> Router {
    Router::new()
        .route("/", get(endpoints::get_pcap_packets))
        .route("/filter", get(endpoints::get_filter_packets))
        .route("/health", get(|| async { "ok" }))
        .route(
            "/import",
            post(endpoints::import_capture).layer(DefaultBodyLimit::max(16 * 1024 * 1024)),
        )
        .route(
            "/export",
            post(endpoints::export_pdf).layer(DefaultBodyLimit::max(32 * 1024 * 1024)),
        )
}

#[cfg(test)]
mod tests {
    use pcap::PacketHeader;

    use super::*;

    fn decode(bytes: &[u8]) -> PacketInfo {
        let header = PacketHeader {
            ts: unsafe { std::mem::zeroed() },
            caplen: bytes.len() as u32,
            len: bytes.len() as u32,
        };
        decode_packet(&Packet::new(&header, bytes))
    }

    #[test]
    fn short_ethernet_frames_keep_their_lengths() {
        let info = decode(&[0; 8]);
        assert_eq!(info.packet_size, Some(8));
        assert!(info.data_link.is_none());
        assert!(info.ip.is_none());
    }

    #[test]
    fn udp_metadata_survives_without_a_tcp_header() {
        let mut frame = [0; 42];
        frame[5] = 2;
        frame[11] = 1;
        frame[12..14].copy_from_slice(&[0x08, 0x00]);
        frame[14] = 0x45;
        frame[17] = 28;
        frame[23] = 17;

        let packet = decode(&frame);
        let ethernet = packet.data_link.as_ref().unwrap();
        assert_eq!(ethernet.src_mac, "00:00:00:00:00:01");
        assert_eq!(ethernet.dst_mac, "00:00:00:00:00:02");
        assert_eq!(packet.ip.as_ref().unwrap().protocol, 17);
        assert!(packet.transport.is_none());
        let filter = PacketFilter {
            src_ip: None,
            dst_ip: None,
            src_port: Some(80),
            dst_port: None,
        };
        assert!(filter_packets(vec![packet], &filter).is_empty());
    }

    #[test]
    fn app_id_is_read_from_the_http_query() {
        assert_eq!(
            weather_app_id("GET /weather?appid=demo HTTP/1.1\r\n")
                .unwrap()
                .app_id,
            "demo"
        );
        assert!(weather_app_id("HTTP/1.1 200 OK\r\n\r\nappid=demo").is_none());
    }
}
