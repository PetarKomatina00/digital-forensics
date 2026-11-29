use axum::{
    Json,
    body::Bytes,
    extract::Query,
    http::{HeaderMap, StatusCode, header},
};

use serde::Deserialize;
use std::{io::Write, path::Path};

use crate::{
    constants,
    models::{ErrorResponse, PacketFilter, PacketInfo},
    report::generate_pdf_report,
    repository::{filter_packets, load_pcap_packets},
};

#[derive(Deserialize)]
pub struct ImportQuery {
    filename: String,
}

pub async fn import_capture(
    Query(query): Query<ImportQuery>,
    body: Bytes,
) -> Result<Json<Vec<PacketInfo>>, (StatusCode, &'static str)> {
    let extension = Path::new(&query.filename)
        .extension()
        .and_then(|extension| extension.to_str());
    if !extension.is_some_and(|extension| {
        extension.eq_ignore_ascii_case("pcap") || extension.eq_ignore_ascii_case("pcapng")
    }) {
        return Err((
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "Choose a .pcap or .pcapng file.",
        ));
    }

    tokio::task::spawn_blocking(move || {
        let mut file = tempfile::NamedTempFile::new().map_err(import_io_error)?;
        file.write_all(&body).map_err(import_io_error)?;
        load_pcap_packets(file.path()).map(Json).map_err(|error| {
            let message = if error.code == "Unsupported capture" {
                "This capture uses an unsupported link type. Import an Ethernet capture."
            } else {
                "The file could not be read as a PCAP or PCAPNG capture."
            };
            (StatusCode::UNPROCESSABLE_ENTITY, message)
        })
    })
    .await
    .map_err(import_io_error)?
}

fn import_io_error(error: impl std::fmt::Display) -> (StatusCode, &'static str) {
    eprintln!("Capture import failed: {error}");
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        "The capture could not be imported.",
    )
}

pub async fn export_pdf(
    Json(packets): Json<Vec<PacketInfo>>,
) -> Result<(HeaderMap, Vec<u8>), (StatusCode, &'static str)> {
    let report = tokio::task::spawn_blocking(move || generate_pdf_report(&packets))
        .await
        .map_err(|error| {
            eprintln!("PDF worker failed: {error}");
            (StatusCode::INTERNAL_SERVER_ERROR, "Could not generate PDF")
        })?
        .map_err(|error| {
            eprintln!("PDF generation failed: {error}");
            (StatusCode::INTERNAL_SERVER_ERROR, "Could not generate PDF")
        })?;

    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, "application/pdf".parse().unwrap());
    headers.insert(
        header::CONTENT_DISPOSITION,
        r#"attachment; filename="packet-capture-report.pdf""#
            .parse()
            .unwrap(),
    );
    Ok((headers, report))
}

pub async fn get_pcap_packets() -> Result<Json<Vec<PacketInfo>>, (StatusCode, String)> {
    load_pcap_packets(constants::PCAP_FILE)
        .map(Json)
        .map_err(capture_response_error)
}

pub async fn get_filter_packets(
    Query(filter): Query<PacketFilter>,
) -> Result<Json<Vec<PacketInfo>>, (StatusCode, String)> {
    load_pcap_packets(constants::PCAP_FILE)
        .map(|packets| Json(filter_packets(packets, &filter)))
        .map_err(capture_response_error)
}

fn capture_response_error(error: ErrorResponse) -> (StatusCode, String) {
    (
        StatusCode::NOT_FOUND,
        format!("{}: {}", error.code, error.error),
    )
}
