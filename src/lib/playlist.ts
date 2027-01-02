/** Only the matching slots move. Hidden tracks keep their exact positions. */
export function playlistOrder(saved: number[], matches: number[], from?: number, to?: number) {
  const members = new Set(matches);
  if (members.size !== matches.length || !matches.length) return null;
  const ordered = [...matches];
  if (from !== undefined || to !== undefined) {
    if (
      from === undefined ||
      to === undefined ||
      ordered[from] === undefined ||
      ordered[to] === undefined
    )
      return null;
    ordered.splice(to, 0, ...ordered.splice(from, 1));
  }
  let next = 0;
  const tracks = saved.map((id) => (members.has(id) ? ordered[next++] : id));
  if (next !== matches.length || sameOrder(saved, tracks)) return null;
  return tracks;
}

export function sameOrder(a: number[], b: number[]) {
  return a.length === b.length && a.every((id, i) => id === b[i]);
}
