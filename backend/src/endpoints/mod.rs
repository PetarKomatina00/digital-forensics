use axum::{
    Json,
    extract::Query,
    http::{HeaderMap, StatusCode, header},
};

use crate::{
    constants,
    models::{ErrorResponse, PacketFilter, PacketInfo},
    report::generate_pdf_report,
    repository::{filter_packets, load_pcap_packets},
};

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
