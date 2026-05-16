export function output(data: unknown, jsonMode: boolean): void {
  if (jsonMode) {
    console.log(JSON.stringify(data, null, 2));
  } else if (typeof data === "string") {
    console.log(data);
  } else {
    // Pretty-print key: value pairs
    for (const [k, v] of Object.entries(data as Record<string, unknown>)) {
      console.log(`  ${k}: ${v}`);
    }
  }
}
