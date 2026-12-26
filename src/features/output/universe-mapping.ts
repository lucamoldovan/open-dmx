import type { UniverseMapping } from "../../types";

export function parseMappings(value: string): UniverseMapping[] {
  const entries = value.split(",").map((entry) => entry.trim()).filter(Boolean);
  if (!entries.length) throw new Error("Enter at least one universe mapping.");
  const seen = new Set<number>();
  return entries.map((entry) => {
    const parts = entry.split("=");
    if (parts.length !== 2) throw new Error(`Invalid mapping "${entry}". Use appUniverse=protocolUniverse.`);
    const applicationUniverse = Number(parts[0].trim());
    const protocolUniverse = Number(parts[1].trim());
    if (!Number.isInteger(applicationUniverse) || applicationUniverse < 1 || seen.has(applicationUniverse)) {
      throw new Error("Application universes must be unique positive integers.");
    }
    if (!Number.isInteger(protocolUniverse) || protocolUniverse < 0 || protocolUniverse > 65535) {
      throw new Error("Protocol universe must be between 0 and 65535.");
    }
    seen.add(applicationUniverse);
    return { applicationUniverse, protocolUniverse };
  });
}
