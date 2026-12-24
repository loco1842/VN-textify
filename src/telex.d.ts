export function telexTransform(
  input: string,
  skipWords?: string[],
  options?: { englishWords?: ReadonlySet<string>; contextWords?: ReadonlySet<string>; tonesAnywhere?: boolean },
): string;
