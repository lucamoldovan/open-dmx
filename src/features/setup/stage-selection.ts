/** Pure fixture-stage selection operations shared by the Setup workspace. */
export function selectAll(ids: string[]): string[] {
  return [...new Set(ids)];
}

export function invertSelection(ids: string[], selected: string[]): string[] {
  const current = new Set(selected);
  return ids.filter((id) => !current.has(id));
}

export function selectEveryNth(ids: string[], step = 2): string[] {
  if (!Number.isInteger(step) || step < 2) throw new Error("Selection interval must be an integer of at least 2.");
  return ids.filter((_, index) => index % step === 0);
}

export function selectByRectangle(
  fixtures: { id: string; x: number; y: number }[],
  rectangle: { left: number; top: number; right: number; bottom: number },
): string[] {
  const left = Math.min(rectangle.left, rectangle.right);
  const right = Math.max(rectangle.left, rectangle.right);
  const top = Math.min(rectangle.top, rectangle.bottom);
  const bottom = Math.max(rectangle.top, rectangle.bottom);
  return fixtures.filter((fixture) => fixture.x >= left && fixture.x <= right && fixture.y >= top && fixture.y <= bottom).map((fixture) => fixture.id);
}
