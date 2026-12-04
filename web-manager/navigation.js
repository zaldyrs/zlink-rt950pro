// Host-only calculations. No GPS, TLE, RF or device input is connected.
const EARTH_MEAN_RADIUS_KM = 6371.0088;
const LIGHT_SPEED_M_S = 299792458;
const rad = (degrees) => degrees * Math.PI / 180;

export function stationGeometry(from, to) {
  const valid = (p) => p && Number.isFinite(p.lat) && p.lat >= -90 && p.lat <= 90 &&
    Number.isFinite(p.lon) && p.lon >= -180 && p.lon <= 180;
  if (!valid(from) || !valid(to)) throw new RangeError("Enter valid latitude and longitude.");
  const a = rad(from.lat), b = rad(to.lat), delta = rad(to.lon - from.lon);
  const h = Math.sin((b - a) / 2) ** 2 + Math.cos(a) * Math.cos(b) * Math.sin(delta / 2) ** 2;
  const central = 2 * Math.atan2(Math.sqrt(Math.max(0, h)), Math.sqrt(Math.max(0, 1 - h)));
  const y = Math.sin(delta) * Math.cos(b);
  const x = Math.cos(a) * Math.sin(b) - Math.sin(a) * Math.cos(b) * Math.cos(delta);
  // Bearing is undefined for coincident or antipodal positions.
  const bearing = Math.hypot(x, y) < 1e-12 ? null : (Math.atan2(y, x) * 180 / Math.PI + 360) % 360;
  return { distanceKm: EARTH_MEAN_RADIUS_KM * central, bearingDeg: bearing };
}

// Classical, first-order line-of-sight approximation, for demonstration only.
// Positive radial speed means the satellite is receding from the observer.
export function dopplerEstimate(downlinkHz, uplinkHz, radialSpeedMs) {
  if (![downlinkHz, uplinkHz, radialSpeedMs].every(Number.isFinite) ||
      downlinkHz <= 0 || uplinkHz <= 0 || Math.abs(radialSpeedMs) > 20000) {
    throw new RangeError("Enter positive frequencies and a radial speed within ±20,000 m/s.");
  }
  const fraction = radialSpeedMs / LIGHT_SPEED_M_S;
  const rxHz = downlinkHz * (1 - fraction);
  const txHz = uplinkHz * (1 + fraction);
  return { rxHz, txHz, rxOffsetHz: rxHz - downlinkHz, txOffsetHz: txHz - uplinkHz };
}
