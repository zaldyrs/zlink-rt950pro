// Screen navigation helpers for synthetic browser data, independent of radios.
export const RADAR_RANGES = Object.freeze([0.5, 1, 2, 5, 10, 20, 50, 100]);
export const SCREEN_MODES = Object.freeze([
  "startup", "home", "communication", "memory", "scan", "receiver", "spectrum", "waterfall", "decoder",
  "navigation", "aprs-radar", "aprs-station", "aprs-setup",
  "sat-select", "sat-track", "sat-doppler", "settings", "connection"
]);

export function nextRadarRange(current, direction) {
  const index = RADAR_RANGES.indexOf(current);
  if (index < 0 || ![-1, 1].includes(direction)) throw new RangeError("Invalid radar range or direction.");
  return RADAR_RANGES[Math.max(0, Math.min(RADAR_RANGES.length - 1, index + direction))];
}

export function nextStationId(stations, selectedId) {
  if (!Array.isArray(stations) || !stations.length) return "";
  const index = stations.findIndex((station) => station.id === selectedId);
  return stations[(index + 1) % stations.length].id;
}

// Selection is ephemeral; deletions and imports can invalidate the selected ID.
export function memoryScreen(memories, selectedId) {
  if (!Array.isArray(memories) || memories.length === 0) return { selectedId: "", start: 0, rows: [] };
  const index = Math.max(0, memories.findIndex((memory) => memory.id === selectedId));
  const start = Math.floor(index / 6) * 6;
  return { selectedId: memories[index].id, start, rows: memories.slice(start, start + 6) };
}

export function stepMemorySelection(memories, selectedId, direction) {
  if (![-1, 1].includes(direction)) throw new RangeError("Invalid memory direction.");
  const screen = memoryScreen(memories, selectedId);
  if (!screen.selectedId) return "";
  const index = memories.findIndex((memory) => memory.id === screen.selectedId);
  return memories[(index + direction + memories.length) % memories.length].id;
}

// Out-of-range stations are excluded, not falsely drawn on the outer ring.
// Heading mode is an explicitly simulated 38-degree heading.
export function radarMarkers(stations, rangeKm, orientation) {
  if (!RADAR_RANGES.includes(rangeKm) || !["north", "heading"].includes(orientation)) throw new RangeError("Invalid radar settings.");
  return stations.filter((station) => Number.isFinite(station.distance) && station.distance >= 0 && station.distance <= rangeKm &&
    Number.isFinite(station.bearing) && station.bearing >= 0 && station.bearing < 360).map((station) => {
    const angle = (station.bearing - (orientation === "heading" ? 38 : 0) - 90) * Math.PI / 180;
    const radius = station.distance / rangeKm * 68;
    return { id: station.id, x: 106 + Math.cos(angle) * radius, y: 82 + Math.sin(angle) * radius };
  });
}
