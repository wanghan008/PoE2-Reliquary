import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

type TargetKind = "temple_entrance" | "ritual_altar";
type OverlayPoint = { x: number; y: number; label: string; kind: TargetKind };
type NavigationViewState = {
  settings: { enabled: boolean; templeEntranceEnabled: boolean; ritualAltarEnabled: boolean; routeEnabled: boolean };
  visibleTargets: OverlayPoint[];
  visibleRoute: OverlayPoint[];
  status: string;
  frame: { sourceReady: boolean; capturedAtEpochMs: number };
};

const canvas = document.querySelector<HTMLCanvasElement>("#navigation-canvas");
const context = canvas?.getContext("2d");
let current: NavigationViewState | null = null;
let resizeObserver: ResizeObserver | null = null;

function resize() {
  if (!canvas || !context) return;
  const ratio = window.devicePixelRatio || 1;
  canvas.width = Math.round(window.innerWidth * ratio);
  canvas.height = Math.round(window.innerHeight * ratio);
  context.setTransform(ratio, 0, 0, ratio, 0, 0);
  draw();
}

function draw() {
  if (!canvas || !context) return;
  context.clearRect(0, 0, window.innerWidth, window.innerHeight);
  if (!current?.settings.enabled || !current.frame.sourceReady) return;

  const route = current.visibleRoute;
  if (route.length > 1) {
    context.save();
    context.beginPath();
    context.moveTo(route[0].x, route[0].y);
    for (const point of route.slice(1)) context.lineTo(point.x, point.y);
    context.strokeStyle = "rgba(255, 210, 105, 0.92)";
    context.lineWidth = 4;
    context.lineJoin = "round";
    context.lineCap = "round";
    context.shadowColor = "rgba(255, 174, 55, 0.8)";
    context.shadowBlur = 12;
    context.stroke();
    context.restore();
  }

  for (const target of current.visibleTargets) {
    context.save();
    context.beginPath();
    context.arc(target.x, target.y, 13, 0, Math.PI * 2);
    const markerColor = target.kind === "temple_entrance" ? "rgba(65, 210, 255, .95)" : "rgba(185, 112, 255, .95)";
    context.fillStyle = markerColor;
    context.shadowColor = markerColor;
    context.shadowBlur = 18;
    context.fill();
    context.lineWidth = 2;
    context.strokeStyle = "rgba(255,255,255,.95)";
    context.stroke();
    context.shadowBlur = 0;
    context.font = "bold 14px sans-serif";
    context.textAlign = "left";
    context.textBaseline = "middle";
    context.fillStyle = "#fff";
    context.shadowColor = "#000";
    context.shadowBlur = 5;
    context.fillText(target.label, target.x + 20, target.y);
    context.restore();
  }
}

void listen<NavigationViewState>("navigation://view-state", (event) => {
  current = event.payload;
  draw();
});

void invoke<NavigationViewState>("get_live_navigation_state")
  .then((state) => { current = state; draw(); })
  .catch(() => { current = null; draw(); });

window.addEventListener("resize", resize);
resizeObserver = new ResizeObserver(resize);
if (canvas?.parentElement) resizeObserver.observe(canvas.parentElement);
resize();
