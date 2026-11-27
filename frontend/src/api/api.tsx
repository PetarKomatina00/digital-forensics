import { backend } from "../constants/constants";
import type { FilterParams, PacketInfo } from "../models/packets";

async function readPackets(path: string): Promise<PacketInfo[]> {
  let response: Response;
  try {
    response = await fetch(`${backend}${path}`);
  } catch {
    throw new Error("Cannot connect to the capture API. Check that the backend is running.");
  }
  if (response.status === 404) {
    throw new Error("The backend could not open get_endpoint.pcapng.");
  }
  if (!response.ok) throw new Error("The capture could not be loaded.");
  return response.json();
}

export function fetch_filtered_data(filters: FilterParams): Promise<PacketInfo[]> {
  const query = new URLSearchParams();
  for (const [key, value] of Object.entries(filters)) {
    if (value !== "" && value !== undefined) query.set(key, String(value));
  }
  return readPackets(`/filter?${query}`);
}

export function fetch_all_data(): Promise<PacketInfo[]> {
  return readPackets("/");
}

export async function fetch_export_pdf(packets: PacketInfo[]): Promise<void> {
  const response = await fetch(`${backend}/export`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(packets),
  });
  if (!response.ok) throw new Error("PDF export failed");

  const url = URL.createObjectURL(await response.blob());
  const link = document.createElement("a");
  link.href = url;
  link.download = "packet-capture-report.pdf";
  document.body.appendChild(link);
  link.click();
  link.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 1_000);
}
