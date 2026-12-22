import { homeDuration, playbackDuration, playbackFrame } from "./bookCamera";

export const filmStart = 11;
export const landing = 39;
export const departure = 44.6;
export const credits = 56;
export type Act = "opening" | "inbound" | "return";

export function actAt(time: number): Act {
  return time < filmStart ? "opening" : time < departure ? "inbound" : "return";
}

// The audio clock governs the camera too, so lost frames never accumulate drift.
export function filmFlight(time: number, layers: number, inward: boolean) {
  if (!inward) return Math.min(homeDuration(layers), Math.max(0, time - departure) * 1000);
  const fraction = Math.min(1, Math.max(0, (time - filmStart) / (landing - filmStart)));
  return playbackDuration(layers) * fraction;
}

export function chapterAt(time: number, layers: number) {
  return playbackFrame(filmFlight(time, layers, true), layers).reached;
}

export function fade(time: number, from: number, to: number, edge: number) {
  const u = Math.max(0, Math.min(1, (time - from) / edge, (to - time) / edge));
  return u * u * (3 - 2 * u);
}
