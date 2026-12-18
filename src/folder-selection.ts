
export type FolderRule = Readonly<{ path: readonly string[]; included: boolean }>;

function inside(path: readonly string[], parent: readonly string[]) {
  return path.length >= parent.length && parent.every((part, i) => part === path[i]);
}

function included(path: readonly string[], rules: readonly FolderRule[]) {
  let closest: FolderRule | undefined;
  for (const rule of rules) {
    if (inside(path, rule.path) && (!closest || closest.path.length < rule.path.length)) closest = rule;
  }
  return closest?.included ?? false;
}

export function folderCheck(path: readonly string[], rules: readonly FolderRule[]): boolean | 'mixed' {
  const parent = included(path, rules);
  return rules.some((rule) => inside(rule.path, path) && rule.included !== parent) ? 'mixed' : parent;
}

export function setFolderCheck(path: readonly string[], rules: readonly FolderRule[], checked: boolean): FolderRule[] {
  const remaining = rules.filter((rule) => !inside(rule.path, path));
  return checked === included(path, remaining) ? remaining : [...remaining, { path, included: checked }];
}
