export function completedImportMessage(label: string, issues: number): string {
  const summary = issues ? ` avec ${issues} problème${issues === 1 ? '' : 's'}` : '';
  return `Import terminé${summary} pour ${label}.`;
}
