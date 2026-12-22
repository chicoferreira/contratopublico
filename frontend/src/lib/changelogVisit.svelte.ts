import { isRecentFeature } from "$lib";
import { CHANGELOG, type ChangelogEntry } from "$lib/changelog";

const STORAGE_KEY = "changelog-last-visit";

export const changelogVisit = $state({ hasUnseen: false });

export function loadChangelogVisit() {
  changelogVisit.hasUnseen = getUnseenEntries().length > 0;
}

/** Marks the changelog as visited and returns the entries that were unseen until now. */
export function visitChangelog(): ChangelogEntry[] {
  const unseen = getUnseenEntries();
  changelogVisit.hasUnseen = false;
  try {
    localStorage.setItem(STORAGE_KEY, new Date().toISOString());
  } catch {}
  return unseen;
}

function getUnseenEntries(): ChangelogEntry[] {
  try {
    const lastVisit = localStorage.getItem(STORAGE_KEY);
    // On a first visit everything is unseen, so only highlight what is recent
    if (lastVisit === null) return CHANGELOG.filter((entry) => isRecentFeature(entry.date));
    return CHANGELOG.filter((entry) => Date.parse(lastVisit) < Date.parse(entry.date));
  } catch {
    // Without storage visits can't be remembered, so nothing should be marked as new
    return [];
  }
}
