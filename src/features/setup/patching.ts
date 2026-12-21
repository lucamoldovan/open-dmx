export type SequentialPatch = {
  id: string;
  profile_id: string;
  mode_name: string;
  universe: number;
  address: { start: number; footprint: number };
};

export type SequentialPatchBatch = {
  patches: SequentialPatch[];
  nextUniverse: number;
  nextAddress: number;
};

/**
 * Build a deterministic, sequential patch batch without mutating project state.
 * Validation/commit remains the caller's responsibility.
 */
export function createSequentialPatchBatch(
  profileId: string,
  modeName: string,
  footprint: number,
  startUniverse: number,
  startAddress: number,
  count: number,
  createId: () => string = () => crypto.randomUUID(),
): SequentialPatchBatch {
  if (!profileId.trim() || !modeName.trim()) throw new Error("A fixture profile and mode are required.");
  if (!Number.isInteger(footprint) || footprint < 1 || footprint > 512) throw new Error("The selected fixture mode has an invalid DMX footprint.");
  if (!Number.isInteger(startUniverse) || startUniverse < 1) throw new Error("Universe must be a positive integer.");
  if (!Number.isInteger(startAddress) || startAddress < 1 || startAddress > 512) throw new Error("The starting address must be between 1 and 512.");
  if (!Number.isInteger(count) || count < 1 || count > 128) throw new Error("Fixture count must be between 1 and 128.");

  let universe = startUniverse;
  let address = startAddress;
  const patches: SequentialPatch[] = [];

  for (let index = 0; index < count; index += 1) {
    if (address + footprint - 1 > 512) {
      universe += 1;
      address = 1;
    }
    patches.push({
      id: createId(),
      profile_id: profileId,
      mode_name: modeName,
      universe,
      address: { start: address, footprint },
    });
    address += footprint;
  }

  if (address > 512) {
    universe += 1;
    address = 1;
  }

  return { patches, nextUniverse: universe, nextAddress: address };
}
