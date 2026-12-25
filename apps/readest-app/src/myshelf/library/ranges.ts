export const RANGE_NAMES = ['size', 'chapters', 'pages'] as const;

/**
 * Reads limits typed as "10, 50, 200". Null when they cannot be used: they must
 * be positive numbers that go up, because every file belongs to exactly one range.
 */
export const readLimits = (typed: string): number[] | null => {
  const parts = typed.split(/[\s,;]+/).filter(Boolean);
  const limits = parts.map(Number);
  const good =
    limits.length > 0 &&
    limits.length <= 20 &&
    limits.every((limit, i) => Number.isFinite(limit) && limit > (limits[i - 1] ?? 0));
  return good ? limits : null;
};

/** A saved setting, or the standard limits if there is none. The engine decides in the same way. */
export const savedLimits = (json: string | null, standard: number[]): number[] => {
  if (!json) return standard;
  try {
    const value: unknown = JSON.parse(json);
    return (Array.isArray(value) && readLimits(value.join(','))) || standard;
  } catch (error) {
    console.warn('The saved ranges could not be read:', error);
    return standard;
  }
};
