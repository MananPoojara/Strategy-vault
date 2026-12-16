/** Loads the knowledge-graph pack from /data/kg/ (frontend-data, served by the gateway with the session check).
 *  /data/kg/CURRENT names the live pack id (one line); a pack is never bundled into the app. */
import {indexGraph, shardOf, type Detail, type Indexed, type UiGraph} from "./model";

export interface LoadedPack { packId: string; base: string; ix: Indexed }

let current: Promise<LoadedPack> | undefined;
const details = new Map<string, Promise<Record<string, Detail>>>();

async function text(url: string) {
  const r = await fetch(url, {credentials: "same-origin"});
  if (!r.ok) throw new Error(r.status === 404 ? "No graph pack is published yet." : `Could not load the graph (${r.status}).`);
  return r.text();
}

export function loadPack(): Promise<LoadedPack> {
  return (current ??= (async () => {
    const packId = (await text("/data/kg/CURRENT")).trim();
    if (!/^[A-Za-z0-9._-]+$/.test(packId)) throw new Error("The graph pack name is not valid.");
    const base = `/data/kg/${packId}/`;
    const g = JSON.parse(await text(base + "ui/graph.json")) as UiGraph;
    return {packId, base, ix: indexGraph(g)};
  })().catch(e => { current = undefined; throw e; }));
}

/** Rules, runs and receipts of one strategy (its ui/detail shard). */
export async function loadDetail(base: string, strategyId: string): Promise<Detail | null> {
  const shard = shardOf(strategyId), key = base + shard;
  let p = details.get(key);
  if (!p) {
    p = text(`${base}ui/detail/${shard}.json`).then(t => JSON.parse(t) as Record<string, Detail>);
    p.catch(() => details.delete(key));
    details.set(key, p);
  }
  return (await p)[strategyId] ?? null;
}
