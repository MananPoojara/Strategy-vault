/** A small stroked icon for the map's controls (24-unit box); `fill` for solid shapes. Decorative: the button carries the name. */
export function Icon({d, fill}: {d: string; fill?: boolean}) {
  return (
    <svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true" focusable="false" fill={fill ? "currentColor" : "none"} stroke={fill ? "none" : "currentColor"}
      strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round"><path d={d} /></svg>
  );
}
