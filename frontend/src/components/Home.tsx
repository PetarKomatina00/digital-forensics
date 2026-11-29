import { useCallback, useEffect, useRef, useState } from "react";
import type { ChangeEvent, FormEvent } from "react";
import { Link } from "react-router-dom";
import { toast } from "react-toastify";
import { fetch_all_data, fetch_export_pdf, fetch_filtered_data, import_capture } from "../api/api";
import type { ImportedCapture, PacketInfo } from "../models/packets";
import PcapTable from "./PcapTable";

const emptyFilters = { src_ip: "", dst_ip: "", src_port: "", dst_port: "" };
const fields = [
  { name: "src_ip", label: "Source IP", placeholder: "e.g. 192.0.2.10" },
  { name: "dst_ip", label: "Destination IP", placeholder: "e.g. 198.51.100.20" },
  { name: "src_port", label: "Source port", placeholder: "Any port" },
  { name: "dst_port", label: "Destination port", placeholder: "Any port" },
] as const;

interface HomeProps {
  capture: ImportedCapture | undefined;
  onImport: (capture: ImportedCapture) => void;
}

export function Home({ capture, onImport }: HomeProps) {
  const fileInput = useRef<HTMLInputElement>(null);
  const [importing, setImporting] = useState(false);
  const [packets, setPackets] = useState<PacketInfo[]>([]);
  const [filters, setFilters] = useState(emptyFilters);
  const [filtered, setFiltered] = useState(false);
  const [loading, setLoading] = useState(true);
  const [exporting, setExporting] = useState(false);
  const [error, setError] = useState("");

  const loadPackets = useCallback(async (values: typeof emptyFilters) => {
    setLoading(true);
    setError("");
    const active = Object.values(values).some((value) => value.trim() !== "");
    try {
      const query = {
        src_ip: values.src_ip.trim(),
        dst_ip: values.dst_ip.trim(),
        ...(values.src_port !== "" ? { src_port: Number(values.src_port) } : {}),
        ...(values.dst_port !== "" ? { dst_port: Number(values.dst_port) } : {}),
      };
      if (capture) {
        setPackets(active ? capture.packets.filter((packet) =>
          (!query.src_ip || packet.ip?.src === query.src_ip) &&
          (!query.dst_ip || packet.ip?.dst === query.dst_ip) &&
          (query.src_port === undefined || packet.transport?.src_port === query.src_port) &&
          (query.dst_port === undefined || packet.transport?.dst_port === query.dst_port)
        ) : capture.packets);
      } else {
        setPackets(active ? await fetch_filtered_data(query) : await fetch_all_data());
      }
      setFiltered(active);
    } catch (err) {
      setError(err instanceof Error ? err.message : "The capture could not be loaded.");
    } finally {
      setLoading(false);
    }
  }, [capture]);

  useEffect(() => { void loadPackets(emptyFilters); }, [loadPackets]);

  async function chooseCapture(event: ChangeEvent<HTMLInputElement>) {
    const file = event.currentTarget.files?.[0];
    event.currentTarget.value = "";
    if (!file) return;
    if (!/\.(pcapng|pcap)$/i.test(file.name)) {
      toast.error("Choose a .pcap or .pcapng file.");
      return;
    }
    if (file.size > 16 * 1024 * 1024) {
      toast.error("Choose a capture up to 16 MiB.");
      return;
    }

    setImporting(true);
    try {
      const imported = await import_capture(file);
      setFilters(emptyFilters);
      onImport({ filename: file.name, packets: imported });
      toast.success(`Imported ${imported.length.toLocaleString()} packets.`);
    } catch (err) {
      toast.error(err instanceof Error ? err.message : "The capture could not be imported.");
    } finally {
      setImporting(false);
    }
  }

  async function exportReport() {
    setExporting(true);
    try {
      await fetch_export_pdf(packets);
      toast.success("PDF report downloaded");
    } catch {
      toast.error("PDF export failed. Please try again.");
    } finally {
      setExporting(false);
    }
  }

  function applyFilters(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    void loadPackets(filters);
  }

  const totalBytes = packets.reduce((total, packet) => total + (packet.packet_size ?? 0), 0);
  const endpointCount = new Set(packets.flatMap((packet) => packet.ip ? [packet.ip.src, packet.ip.dst] : [])).size;
  const appIdCount = packets.filter((packet) => packet.http?.app_id).length;
  const stats = [
    { label: "Packets", value: packets.length, caption: filtered ? "Matching packets" : "In this capture", mark: "▤", color: "cyan" },
    { label: "Captured bytes", value: totalBytes, caption: "Total packet length", mark: "↔", color: "blue" },
    { label: "IP endpoints", value: endpointCount, caption: "Unique addresses", mark: "◎", color: "violet" },
    { label: "App ID matches", value: appIdCount, caption: "Packets containing an App ID", mark: "#", color: "amber" },
  ];

  return (
    <>
      <section className="page-heading">
        <div>
          <div className="eyebrow"><span /> Capture workspace</div>
          <h1>Packet explorer</h1>
          <p>Inspect packet metadata, narrow your results, and export a forensic report.</p>
          {capture && <p className="capture-filename">Capture: {capture.filename}</p>}
        </div>
        <div className="heading-actions">
          <input ref={fileInput} type="file" hidden accept=".pcap,.pcapng" aria-label="Capture file" onChange={chooseCapture} />
          <button className="button secondary" type="button" disabled={loading || importing} onClick={() => fileInput.current?.click()}>
            {importing ? "Importing…" : "Import capture"}
          </button>
          <Link className="button secondary" to="/histogram" state={{ data: packets }}>View traffic analysis <span aria-hidden="true">→</span></Link>
          <button className="button primary" onClick={exportReport} disabled={loading || importing || exporting || !packets.length}>
            <span aria-hidden="true">↓</span> {exporting ? "Generating PDF…" : "Export PDF"}
          </button>
        </div>
      </section>

      <section className="stats" aria-label="Capture summary">
        {stats.map(({ label, value, caption, mark, color }) => (
          <article className="stat" key={label}>
            <div className="stat-heading"><span className={`stat-icon ${color}`} aria-hidden="true">{mark}</span>{label}</div>
            <strong>{loading ? "—" : value.toLocaleString()}</strong>
            <small>{caption}</small>
          </article>
        ))}
      </section>

      <section className="panel filter-panel" aria-labelledby="filter-heading">
        <div className="section-heading"><h2 id="filter-heading">Packet filters</h2><p>Filter the capture by source or destination.</p></div>
        <form className="filter-form" onSubmit={applyFilters}>
          {fields.map(({ name, label, placeholder }) => {
            const isPort = name.endsWith("_port");
            return <label key={name}>{label}
              <input type={isPort ? "number" : "text"} min={isPort ? 0 : undefined} max={isPort ? 65535 : undefined}
                placeholder={placeholder} value={filters[name]} onChange={(event) => setFilters({ ...filters, [name]: event.target.value })} />
            </label>;
          })}
          <div className="filter-actions">
            <button className="button secondary" type="button" disabled={loading || importing} onClick={() => {
              setFilters(emptyFilters);
              void loadPackets(emptyFilters);
            }}>Reset</button>
            <button className="button apply" type="submit" disabled={loading || importing}>Apply filters</button>
          </div>
        </form>
      </section>

      <PcapTable packets={packets} filtered={filtered} loading={loading} error={error} onRetry={() => void loadPackets(filters)} />
    </>
  );
}
