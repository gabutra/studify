// Pure pixel generator: no DOM, so node can test it.
export function makeTexture({ size = 256, studs = 4, color = [163, 162, 165], relief = 1, grain = 6 } = {}) {
  const px = new Uint8ClampedArray(size * size * 4);
  const cell = size / studs;
  const radius = cell * 0.3;
  const shadow = cell * 0.08;
  let seed = 1;
  const rand = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      const dx = (x % cell) + 0.5 - cell / 2;
      const dy = (y % cell) + 0.5 - cell / 2;
      const d = Math.hypot(dx, dy);
      let light = (rand() - 0.5) * grain;
      if (d <= radius) {
        // rim lit from the top-left, flat top slightly brighter
        light += d > radius * 0.78 ? (-(dx + dy) / d) * 40 * relief : 10 * relief;
      } else if (Math.hypot(dx - shadow, dy - shadow) <= radius) {
        light -= 35 * relief;
      }
      px.set([color[0] + light, color[1] + light, color[2] + light, 255], (y * size + x) * 4);
    }
  }
  return px;
}
