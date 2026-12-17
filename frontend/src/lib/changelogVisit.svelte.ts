import { CHANGELOG } from "$lib/changelog";

const STORAGE_KEY = "changelog-last-visit";

export const changelogVisit = $state({ hasUnseen: false });

export function loadChangelogVisit() {
  try {
    const lastVisit = localStorage.getItem(STORAGE_KEY);
    changelogVisit.hasUnseen =
      lastVisit === null || Date.parse(lastVisit) < Date.parse(CHANGELOG[0].date);
  } catch {}
}

export function markChangelogVisited() {
  changelogVisit.hasUnseen = false;
  try {
    localStorage.setItem(STORAGE_KEY, new Date().toISOString());
  } catch {}
}
