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
    return [];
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

export async function import_capture(file: File): Promise<PacketInfo[]> {
  const query = new URLSearchParams({ filename: file.name });
  let response: Response;
  try {
    response = await fetch(`${backend}/import?${query}`, {
      method: "POST",
      body: file,
    });
  } catch {
    throw new Error("Cannot connect to the capture API. Check that the backend is running.");
  }
  if (response.status === 413) throw new Error("Choose a capture up to 16 MiB.");
  if (response.status === 415 || response.status === 422) throw new Error(await response.text());
  if (!response.ok) throw new Error("The capture could not be imported.");
  return response.json();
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
