export function formatDate(date: Date): string {
  return new Intl.DateTimeFormat("en-GB", {
    day: "2-digit",
    month: "short",
    year: "numeric",
    timeZone: "UTC",
  }).format(date);
}

export function sortByDateDesc<T extends { data: { date: Date } }>(
  entries: readonly T[],
): T[] {
  return [...entries].sort(
    (left, right) => right.data.date.getTime() - left.data.date.getTime(),
  );
}
