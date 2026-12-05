import { writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import * as k from "../../kit/iso-kit.mjs";
import { kitScript } from "../../scripts/inline-kit.mjs";

const HERE = dirname(fileURLToPath(import.meta.url));
const theme = process.argv.includes("--light") ? "light" : "dark";

const WIDTH = 1200;
const HEIGHT = 900;

const P = k.fitProjection(
  [
    [-400, -300, 0], [400, 300, 0],
    [-350, -200, 100], [350, 200, 100],
    [-350, 200, 80], [350, -200, 150],
    [280, -16, 250], [280, 260, 20],
    [-300, 230, 100], [-220, 230, 30],
  ],
  WIDTH,
  HEIGHT,
  { pad: 40, azimuth: 42, elevation: 30 },
);

const S = (paths, style) => k.solidSvg(paths, style);
const L = (d, style) => k.lineSvg(d, style);
const D = (points, style) => k.dotsSvg(points, style);
const W = (from, to, style) => k.wireSvg(from, to, style);
const F = (transform, text, style) => k.faceTextSvg(transform, text, style);
const iso = (pt) => k.iso(pt, P);

const LO = "var(--lo)";
const MID = "var(--mid)";
const HI = "var(--hi)";
const LIT = "var(--lit)";
const FAINT = "var(--faint)";

function basePlate() {
  const out = [];
  // Main plate
  out.push(S(k.slabOf({ x: -400, y: -300, w: 800, d: 600 }, -20, 20, P, 8), { tone: LO }));
  // Grooves
  out.push(S(k.slabOf({ x: -380, y: -280, w: 760, d: 5 }, -18, 2, P, 3), { tone: FAINT }));
  out.push(S(k.slabOf({ x: -380, y: 275, w: 760, d: 5 }, -18, 2, P, 3), { tone: FAINT }));
  out.push(S(k.slabOf({ x: -380, y: -280, w: 5, d: 560 }, -18, 2, P, 3), { tone: FAINT }));
  out.push(S(k.slabOf({ x: 375, y: -280, w: 5, d: 560 }, -18, 2, P, 3), { tone: FAINT }));
  // Corner screws
  for (const [x, y] of [[-390, -290], [390, -290], [-390, 290], [390, 290]]) {
    out.push(S(k.cylinder(x, y, 3, -20, 8, P, 24), { tone: MID }));
  }
  // Label plate
  out.push(S(k.slabOf({ x: -150, y: -295, w: 300, d: 3 }, 5, 15, P, 3), { tone: MID }));
  out.push(F(k.topMatrix([0, -287], 20, P), "SECURITY PLATFORM LAUNCH FACILITY", { size: 12, tone: HI, anchor: "middle" }));
  return out.join("");
}

function strategyDesk() {
  const out = [];
  // Desk
  out.push(S(k.slabOf({ x: -350, y: -200, w: 120, d: 80 }, 0, 75, P, 8), { tone: MID }));
  out.push(S(k.slabOf({ x: -350, y: -200, w: 120, d: 80 }, 75, 5, P, 8), { tone: HI }));
  for (const [x, y] of [[-340, -190], [-240, -190], [-340, -120], [-240, -120]]) {
    out.push(S(k.slabOf({ x, y, w: 8, d: 8 }, 0, 75, P, 8), { tone: MID }));
  }
  // Monitor
  out.push(S(k.slabOf({ x: -320, y: -180, w: 60, d: 15 }, 83, 8, P, 4), { tone: LO }));
  out.push(S(k.slabOf({ x: -320, y: -178, w: 60, d: 2 }, 91, 40, P, 4), { tone: LIT }));
  out.push(S(k.slabOf({ x: -295, y: -165, w: 10, d: 10 }, 83, 25, P, 4), { tone: MID }));
  // Threat board
  out.push(S(k.slabOf({ x: -310, y: -130, w: 40, d: 3 }, 83, 30, P, 4), { tone: HI }));
  for (const [x, y, z] of [[-305, -129, 15], [-295, -129, 25], [-305, -116, 20], [-295, -116, 10]]) {
    out.push(S(k.cylinder(x, y, 1.5, 83, z, P, 16), { tone: LIT }));
  }
  // Labels
  for (const [i, txt] of ["THREAT MODEL", "PRODUCT SCOPE", "ARCHITECTURE", "PLANNING"].entries()) {
    out.push(F(k.topMatrix([-350, -110 + i * 10], 90, P), txt, { size: 8, tone: MID }));
  }
  return out.join("");
}

function validationZone() {
  const out = [];
  // Tunnel frame
  for (const [x, y] of [[-100, -200], [100, -200], [-100, -100], [100, -100]]) {
    out.push(S(k.slabOf({ x, y, w: 12, d: 12 }, 0, 180, P, 4), { tone: MID }));
  }
  out.push(S(k.slabOf({ x: -100, y: -200, w: 212, d: 12 }, 180, 12, P, 4), { tone: MID }));
  out.push(S(k.slabOf({ x: -100, y: -100, w: 212, d: 12 }, 180, 12, P, 4), { tone: MID }));
  out.push(S(k.slabOf({ x: -100, y: -200, w: 12, d: 100 }, 0, 12, P, 4), { tone: MID }));
  out.push(S(k.slabOf({ x: 100, y: -200, w: 12, d: 100 }, 0, 12, P, 4), { tone: MID }));
  // Test articles
  for (const a of [
    { x: -60, y: -170, label: "THREAT INTEL", color: LIT },
    { x: -10, y: -170, label: "VULN RESEARCH", color: HI },
    { x: 40, y: -170, label: "COMPETITIVE", color: MID },
  ]) {
    out.push(S(k.slabOf({ x: a.x, y: a.y, w: 35, d: 25 }, 0, 20, P, 4), { tone: a.color }));
    out.push(F(k.topMatrix([a.x + 17, a.y - 10], 25, P), a.label, { size: 6, tone: HI, anchor: "middle" }));
  }
  // Data flow wires
  out.push(W({ x: -43, y: -170, z: 20 }, { x: 7, y: -170, z: 20 }, { r: 2, tone: LIT }));
  out.push(W({ x: 7, y: -170, z: 20 }, { x: 57, y: -170, z: 20 }, { r: 2, tone: HI }));
  out.push(F(k.topMatrix([0, -220], 5, P), "VALIDATION ZONE", { size: 10, tone: HI, anchor: "middle" }));
  return out.join("");
}

function buildZone() {
  const out = [];
  // Bay floor
  out.push(S(k.slabOf({ x: -180, y: 20, w: 360, d: 200 }, 0, 3, P, 4), { tone: LO }));
  // Grid lines
  for (const y of [60, 100, 140]) {
    out.push(S(k.slabOf({ x: -180, y, w: 360, d: 1 }, 3, 1, P, 2), { tone: FAINT }));
  }
  for (const x of [-60, 60]) {
    out.push(S(k.slabOf({ x, y: 20, w: 1, d: 200 }, 3, 1, P, 2), { tone: FAINT }));
  }
  // Build stations
  const stations = [
    { x: -140, y: 40, label: "CORE ENGINE", detail: "Rust/Go\nAF_XDP/eBPF", color: LIT },
    { x: -70, y: 40, label: "CONTROL PLANE", detail: "Go\nmTLS/RBAC", color: HI },
    { x: 0, y: 40, label: "WIFI MODULE", detail: "Kernel\n802.11", color: MID },
    { x: -140, y: 120, label: "HARDENING", detail: "eBPF XDP/TC\nCanaries", color: MID },
    { x: -70, y: 120, label: "DASHBOARD", detail: "React/TS\nWebSocket", color: HI },
    { x: 0, y: 120, label: "AGENTS", detail: "WASM\nSOAR-lite", color: LIT },
  ];
  for (const s of stations) {
    out.push(S(k.slabOf({ x: s.x, y: s.y, w: 50, d: 50 }, 0, 10, P, 4), { tone: s.color }));
    out.push(S(k.slabOf({ x: s.x + 5, y: s.y + 5, w: 40, d: 40 }, 10, 50, P, 4), { tone: s.color }));
    out.push(F(k.topMatrix([s.x + 25, s.y - 10], 70, P), s.label, { size: 7, tone: HI, anchor: "middle" }));
    out.push(F(k.topMatrix([s.x + 25, s.y + 55, 10], P), s.detail, { size: 5, tone: MID, anchor: "middle" }));
  }
  // Conveyor
  out.push(S(k.slabOf({ x: -160, y: 95, w: 320, d: 8 }, 3, 3, P, 3), { tone: FAINT }));
  for (let i = 0; i < 10; i++) {
    out.push(S(k.cylinder(-145 + i * 35, 99, 4, 3, 10, P, 20), { tone: MID }));
  }
  out.push(F(k.topMatrix([0, -10, 5], P), "BUILD ZONE — 6 STATIONS", { size: 10, tone: HI, anchor: "middle" }));
  return out.join("");
}

function efficacyTest() {
  const out = [];
  // Test stand
  out.push(S(k.slabOf({ x: 250, y: -50, w: 60, d: 60 }, 0, 150, P, 8), { tone: MID }));
  out.push(S(k.slabOf({ x: 240, y: -20, w: 80, d: 8 }, 150, 8, P, 4), { tone: HI }));
  out.push(S(k.cylinder(280, -16, 8, 150, 20, P, 24), { tone: LIT }));
  // Rocket stages
  for (const s of [
    { x: 280, y: -16, z: 150, h: 40, r: 20, label: "MVP", color: LIT },
    { x: 280, y: -16, z: 195, h: 35, r: 18, label: "V1", color: HI },
    { x: 280, y: -16, z: 235, h: 30, r: 16, label: "V2", color: MID },
  ]) {
    out.push(S(k.cylinder(s.x, s.y, s.r, s.z, s.h, P, 32), { tone: s.color }));
    out.push(F(k.sideMatrix([s.x, s.y, s.z + s.h/2], P, "y"), s.label, { size: 7, tone: s.color, anchor: "start" }));
  }
  // Separation rings
  for (const z of [190, 230]) {
    out.push(S(k.cylinder(280, -16, 22, z, 3, P, 24), { tone: FAINT }));
    for (let i = 0; i < 4; i++) {
      out.push(S(k.cylinder(280 + 18 * Math.cos(i * Math.PI/2), -16 + 18 * Math.sin(i * Math.PI/2), 2, z, 5, P, 16), { tone: MID }));
    }
  }
  out.push(F(k.topMatrix([280, -90, 5], P), "EFFICACY TEST", { size: 10, tone: HI, anchor: "middle" }));
  return out.join("");
}

function launchPad() {
  const out = [];
  // Pad
  out.push(S(k.slabOf({ x: 200, y: 180, w: 160, d: 100 }, 0, 10, P, 4), { tone: LO }));
  out.push(S(k.slabOf({ x: 250, y: 190, w: 60, d: 80 }, 10, 15, P, 4), { tone: FAINT }));
  out.push(S(k.slabOf({ x: 250, y: 190, w: 60, d: 80 }, 25, 2, P, 4), { tone: LIT }));
  // Hold-down arms
  for (const [x, y] of [[220, 200], [220, 260], [340, 200], [340, 260]]) {
    out.push(S(k.slabOf({ x, y, w: 15, d: 15 }, 0, 40, P, 4), { tone: MID }));
    out.push(S(k.slabOf({ x: x - 5, y: y + 5, w: 25, d: 5 }, 40, 5, P, 4), { tone: HI }));
    out.push(S(k.cylinder(x + 18, y + 7, 4, 40, 8, P, 16), { tone: LIT }));
  }
  // Launch tower
  out.push(S(k.slabOf({ x: 370, y: 190, w: 20, d: 40 }, 0, 200, P, 8), { tone: MID }));
  for (let i = 0; i < 4; i++) {
    out.push(S(k.slabOf({ x: 365, y: 195 + i * 45, w: 50, d: 5 }, 0, 5, P, 4), { tone: HI }));
  }
  // Labels
  out.push(F(k.topMatrix([280, 160, 5], P), "LAUNCH PAD", { size: 10, tone: HI, anchor: "middle" }));
  out.push(F(k.topMatrix([280, 300, 5], P), "CERTS • DOCS • OUTREACH", { size: 7, tone: HI, anchor: "middle" }));
  return out.join("");
}

function growthZone() {
  const out = [];
  // Desk
  out.push(S(k.slabOf({ x: -350, y: 180, w: 120, d: 80 }, 0, 75, P, 8), { tone: MID }));
  out.push(S(k.slabOf({ x: -350, y: 180, w: 120, d: 80 }, 75, 5, P, 8), { tone: HI }));
  for (const [x, y] of [[-340, 190], [-240, 190], [-340, 250], [-240, 250]]) {
    out.push(S(k.slabOf({ x, y, w: 8, d: 8 }, 0, 75, P, 8), { tone: MID }));
  }
  // Satellite dishes
  for (const d of [
    { x: -300, y: 200, angle: 30 },
    { x: -280, y: 200, angle: 45 },
    { x: -260, y: 200, angle: 60 },
  ]) {
    out.push(S(k.cylinder(d.x, d.y, 5, 0, 80, P, 16), { tone: MID }));
    out.push(S(k.slabOf({
      x: d.x + 10 * Math.cos(d.angle * Math.PI/180),
      y: d.y + 10 * Math.sin(d.angle * Math.PI/180),
      w: 20, d: 3
    }, 80, 15, P, 4), { tone: LIT }));
    out.push(S(k.cylinder(d.x, d.y, 2, 0, 90, P, 12), { tone: FAINT }));
  }
  // Collectors
  for (const c of [
    { x: -340, y: 230, label: "COWRIE" },
    { x: -310, y: 230, label: "DIONAEA" },
    { x: -280, y: 230, label: "CONPOT" },
    { x: -250, y: 230, label: "SPAM TRAP" },
    { x: -220, y: 230, label: "CT LOG" },
  ]) {
    out.push(S(k.slabOf({ x: c.x, y: c.y, w: 20, d: 15 }, 0, 12, P, 4), { tone: MID }));
    out.push(S(k.cylinder(c.x + 10, c.y + 7, 1.5, 0, 25, P, 12), { tone: LIT }));
    out.push(F(k.topMatrix([c.x + 10, c.y - 5, 15], P), c.label, { size: 5, tone: HI, anchor: "middle" }));
  }
  out.push(F(k.topMatrix([-290, 160, 5], P), "GROWTH — THREAT FEED", { size: 10, tone: HI, anchor: "middle" }));
  return out.join("");
}

function pipelines() {
  const out = [];
  // Strategy → Validation
  out.push(W({ x: -230, y: -160, z: 40 }, { x: -112, y: -160, z: 40 }, { r: 3, tone: LIT }));
  // Validation → Build
  out.push(W({ x: 112, y: -160, z: 40 }, { x: -180, y: 70, z: 40 }, { r: 3, tone: HI }));
  // Build → Efficacy
  out.push(W({ x: 70, y: 70, z: 80 }, { x: 230, y: 0, z: 120 }, { r: 3, tone: LIT }));
  // Efficacy → Launch
  out.push(W({ x: 290, y: -16, z: 150 }, { x: 290, y: 150, z: 20 }, { r: 3, tone: HI }));
  // Launch → Growth (feedback)
  out.push(W({ x: 280, y: 230, z: 10 }, { x: -230, y: 230, z: 10 }, { r: 3, tone: MID }));
  return out.join("");
}

function readouts() {
  const out = [];
  const lines = [
    { y: -260, text: "MVP: ████░░░░░░ 40%", tone: LIT },
    { y: -250, text: "V1:  ░░░░░░░░░░  0%", tone: HI },
    { y: -240, text: "V2:  ░░░░░░░░░░  0%", tone: MID },
    { y: -230, text: "FP RATE: 0.08% ✓", tone: LIT },
    { y: -220, text: "LINE RATE: 8.2 Gbps", tone: MID },
    { y: -210, text: "VULN SLA: 72h READY", tone: HI },
  ];
  for (const l of lines) {
    out.push(F(k.topMatrix([-300, l.y, 5], P), l.text, { size: 9, tone: l.tone }));
  }
  return out.join("");
}

// ============================================================
// COMPOSE
// ============================================================

const svg = k.figureSvg({
  width: WIDTH,
  height: HEIGHT,
  title: "Security Platform Launch Facility",
  hint: "Hover for phase details • Six zones connected by data pipelines",
  readout: "MVP 40% • FP 0.08% • 8.2 Gbps • 72h SLA",
  body: [
    basePlate(),
    strategyDesk(),
    validationZone(),
    buildZone(),
    efficacyTest(),
    launchPad(),
    growthZone(),
    pipelines(),
    readouts(),
  ],
});

const body = k.plateHtml({
  fig: "Fig 1",
  title: "Security Platform Launch Facility",
  hint: "Hover for phase details • Six zones connected by data pipelines",
  readout: "MVP 40% • FP 0.08% • 8.2 Gbps • 72h SLA",
  keys: [
    { mark: "lit", label: "Critical path / MVP target" },
    { mark: "hi", label: "Active build station / v1 scope" },
    { mark: "mid", label: "Supporting system / v2 scope" },
    { mark: "lo", label: "Foundation / infrastructure" },
  ],
  caption:
    "A launch facility metaphor for the 19-work-item security platform plan. Strategy (mission control) feeds validation (wind tunnel) into build (assembly bay) where 6 stations construct core engine, control plane, WiFi, hardening, dashboard, and agents. Efficacy (test stand) validates integrated rocket stages (MVP, v1, v2). Launch (pad) deploys certifications, docs, outreach. Growth (expanded mission control) runs threat feed collectors and satellite dishes. Pipelines connect each phase; readouts show live metrics.",
  body: `<div class="iso-stage">${svg}</div>`,
});

writeFileSync(join(HERE, theme === "light" ? "security-platform-light.html" : "security-platform.html"), k.pageHtml({ title: "Security Platform Launch Facility", theme, body, script: kitScript() + "" }));
console.log("Built", theme === "light" ? "security-platform-light.html" : "security-platform.html");