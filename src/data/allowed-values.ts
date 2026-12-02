// Allowed values of the fields that take a fixed set of values.
// They live in their own file so that the TypeScript types (types.ts) and the
// validation script (scripts/validate-data.ts) share one single list.

export const CATEGORIES = ['Fermion', 'Boson'] as const
export const PARTICLE_TYPES = ['Quark', 'Lepton', 'Gauge', 'Scalar'] as const
export const SPINS = [0, 0.5, 1] as const
