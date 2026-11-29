import { Fragment, useEffect, useState } from "react";
import type { PacketInfo } from "../models/packets";

const pageSize = 10;

interface Props {
  packets: PacketInfo[];
  filtered: boolean;
  loading: boolean;
  error: string;
  onRetry: () => void;
}

function PacketDetails({ packet }: { packet: PacketInfo }) {
  const layers = [
    { name: "Ethernet", fields: [["Source MAC", packet.data_link?.src_mac], ["Destination MAC", packet.data_link?.dst_mac], ["EtherType", packet.data_link && `0x${packet.data_link.ethertype.toString(16).padStart(4, "0")}`]] },
    { name: "IPv4", fields: [["Protocol", packet.ip?.protocol], ["Time to live", packet.ip?.ttl], ["Header length", packet.ip && `${packet.ip.header_len * 4} bytes`], ["Total length", packet.ip && `${packet.ip.total_len} bytes`]] },
    { name: "TCP", fields: [["Sequence", packet.transport?.seq], ["Acknowledgment", packet.transport?.ack], ["Header length", packet.transport && `${packet.transport.header_len * 4} bytes`], ["Flags", packet.transport && `0x${packet.transport.flags.toString(16).padStart(2, "0")}`]] },
  ];

  return <div className="packet-details">
    {layers.map(({ name, fields }) => <section key={name}>
      <h3>{name}</h3>
      <dl>{fields.map(([label, value]) => <div key={label}><dt>{label}</dt><dd>{value ?? "—"}</dd></div>)}</dl>
    </section>)}
    {packet.transport?.payload && <details className="payload">
      <summary>View raw TCP payload</summary>
      <pre>{packet.transport.payload}</pre>
    </details>}
  </div>;
}

export default function PcapTable({ packets, filtered, loading, error, onRetry }: Props) {
  const [page, setPage] = useState(0);
  const [expanded, setExpanded] = useState<number | null>(null);
  useEffect(() => { setPage(0); setExpanded(null); }, [packets]);
  const pageCount = Math.ceil(packets.length / pageSize);
  const start = page * pageSize;
  const end = Math.min(start + pageSize, packets.length);

  return (
    <section className="panel packet-panel" aria-labelledby="packets-heading" aria-busy={loading}>
      <div className="section-heading table-heading">
        <div><h2 id="packets-heading">Captured packets</h2><p>Expand a row to inspect its protocol headers.</p></div>
        <span className="count-pill">{packets.length.toLocaleString()} {filtered ? "matching" : "captured"}</span>
      </div>
      {loading ? <div className="table-status" role="status">Loading capture…</div> : error ? (
        <div className="table-status" role="alert"><p>{error}</p><button className="button secondary" onClick={onRetry}>Retry</button></div>
      ) : !packets.length ? <div className="table-status" role="status">{filtered ? "No packets match these filters." : "No packets to display. Import a .pcap or .pcapng file to get started."}</div> : (
        <>
          <div className="table-scroll">
            <table>
              <thead><tr><th aria-label="Details" /><th scope="col">No.</th><th scope="col">Source</th><th scope="col">Destination</th><th scope="col">Protocol</th><th scope="col">Length</th><th scope="col">Finding</th></tr></thead>
              <tbody>{packets.slice(start, end).map((packet, offset) => {
                const number = start + offset + 1;
                const open = expanded === number;
                const protocol = packet.ip?.protocol;
                return <Fragment key={number}>
                  <tr className={open ? "expanded-row" : undefined}>
                    <td><button className="row-toggle" aria-expanded={open} aria-label={`Packet ${number} details`}
                      onClick={() => setExpanded(open ? null : number)}>{open ? "−" : "+"}</button></td>
                    <td className="mono muted">{String(number).padStart(2, "0")}</td>
                    <td className="mono">{packet.ip?.src ?? "—"}{packet.transport && <small> :{packet.transport.src_port}</small>}</td>
                    <td className="mono">{packet.ip?.dst ?? "—"}{packet.transport && <small> :{packet.transport.dst_port}</small>}</td>
                    <td><span className="protocol-pill">{protocol === 6 ? "TCP" : protocol === 17 ? "UDP" : protocol === 1 ? "ICMP" : protocol ?? "—"}</span></td>
                    <td className="mono">{packet.packet_size ?? "—"}{packet.packet_size != null && <small> B</small>}</td>
                    <td>{packet.http?.app_id ? <span className="finding-pill">App ID present</span> : <span className="muted">—</span>}</td>
                  </tr>
                  {open && <tr className="detail-row"><td colSpan={7}><PacketDetails packet={packet} /></td></tr>}
                </Fragment>;
              })}</tbody>
            </table>
          </div>
          <div className="table-footer">
            <span>Showing {start + 1}–{end} of {packets.length} packets</span>
            <div className="pagination">
              <button className="row-toggle" aria-label="Previous page" disabled={page === 0} onClick={() => { setPage(page - 1); setExpanded(null); }}>‹</button>
              <span>{page + 1} / {pageCount}</span>
              <button className="row-toggle" aria-label="Next page" disabled={page + 1 >= pageCount} onClick={() => { setPage(page + 1); setExpanded(null); }}>›</button>
            </div>
          </div>
        </>
      )}
    </section>
  );
}
