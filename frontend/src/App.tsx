import { useState } from "react";
import type { ImportedCapture } from "./models/packets";
import { NavLink, Route, Routes } from "react-router-dom";
import { ToastContainer } from "react-toastify";
import { Home } from "./components/Home";
import { Histogram } from "./components/Histogram";
import "react-toastify/dist/ReactToastify.css";
import "./App.css";

export default function App() {
  const [capture, setCapture] = useState<ImportedCapture>();
  return (
    <div className="app-shell">
      <header className="topbar">
        <div className="topbar-inner">
          <NavLink to="/" className="brand">
            <span className="brand-mark" aria-hidden="true">∿</span>
            <span>Digital Forensics<small>Network analysis</small></span>
          </NavLink>
          <nav aria-label="Main navigation">
            <NavLink to="/" end>Packet explorer</NavLink>
            <NavLink to="/histogram">Traffic analysis</NavLink>
          </nav>
          <span className="workspace-label"><span /> Local workspace</span>
        </div>
      </header>
      <main className="workspace">
        <Routes>
          <Route path="/" element={<Home capture={capture} onImport={setCapture} />} />
          <Route path="/histogram" element={<Histogram capture={capture} />} />
        </Routes>
      </main>
      <ToastContainer position="bottom-right" theme="dark" />
    </div>
  );
}
