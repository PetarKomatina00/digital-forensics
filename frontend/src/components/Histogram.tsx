import { useEffect, useState } from "react";
import { Area, AreaChart, CartesianGrid, ResponsiveContainer, Tooltip, XAxis, YAxis } from "recharts";
import { Link, useLocation } from "react-router-dom";
import type { ImportedCapture, PacketInfo } from "../models/packets";
import { fetch_all_data } from "../api/api";

export function Histogram({ capture }: { capture: ImportedCapture | undefined }) {
  const location = useLocation();
  const passed = (location.state as { data?: PacketInfo[] } | null)?.data ?? capture?.packets;
  const [loaded, setLoaded] = useState<PacketInfo[]>();
  const [error, setError] = useState(false);

  useEffect(() => {
    if (passed) return;
    let current = true;
    fetch_all_data().then((packets) => { if (current) setLoaded(packets); })
      .catch(() => { if (current) setError(true); });
    return () => { current = false; };
  }, [passed]);

  const packets = passed ?? loaded;
  const chart = packets?.map((packet, index) => ({ number: index + 1, bytes: packet.packet_size }));
  return (
    <>
      <section className="page-heading">
        <div><div className="eyebrow"><span /> Capture workspace</div><h1>Traffic analysis</h1><p>Compare packet lengths in capture order.</p></div>
        <Link className="button secondary" to="/">← Packet explorer</Link>
      </section>
      <section className="panel chart-panel" aria-labelledby="chart-title">
        <div className="section-heading"><h2 id="chart-title">Packet length</h2><p>Captured bytes per packet</p></div>
        {chart?.length ? <div className="chart" role="img" aria-label="Area chart of packet lengths in bytes">
          <ResponsiveContainer width="100%" height="100%">
            <AreaChart data={chart} margin={{ top: 14, right: 22, bottom: 18, left: 8 }}>
              <defs><linearGradient id="traffic-fill" x1="0" x2="0" y1="0" y2="1"><stop offset="0%" stopColor="#5ce4d2" stopOpacity={0.32} /><stop offset="100%" stopColor="#5ce4d2" stopOpacity={0.02} /></linearGradient></defs>
              <CartesianGrid vertical={false} stroke="#28394a" />
              <XAxis dataKey="number" stroke="#9aafc3" tickLine={false} label={{ value: "Packet number", position: "insideBottom", offset: -12, fill: "#9aafc3" }} />
              <YAxis stroke="#9aafc3" tickLine={false} allowDecimals={false} />
              <Tooltip labelFormatter={(label) => `Packet ${label}`} formatter={(value) => [`${value} B`, "Length"]} contentStyle={{ background: "#172636", border: "1px solid #2b4153", borderRadius: 8 }} labelStyle={{ color: "#eaf2f9" }} />
              <Area type="linear" dataKey="bytes" stroke="#5ce4d2" strokeWidth={2} fill="url(#traffic-fill)" dot={chart.length < 20} />
            </AreaChart>
          </ResponsiveContainer>
        </div> : <div className="table-status" role="status">{error ? "The capture could not be loaded." : packets ? "No packets available to chart." : "Loading capture…"}</div>}
      </section>
    </>
  );
}
