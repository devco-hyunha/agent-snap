// 세션 목록 액션 훅(이름 변경·ID 복사·고정·복제·보관·복원)
import { createSignal } from "solid-js";
import { getLocale } from "../../constants/locale";
import type { SessionSummaryItem } from "../../state/session/types.ts";
import { useToast } from "../../state/toast/toast";
import {
  archiveSession,
  fetchArchivedSessions,
  forkSession,
  renameSession,
  restoreArchivedSession,
} from "../../state/session/session-actions";
import {
  loadPinnedSessions,
  savePinnedSessions,
  togglePinId,
} from "../../state/session/session-pins.ts";

export const useSessionListActions = (
  getSelected: () => string | null,
  onSelect: (id: string) => void,
  refresh: () => Promise<void>,
) => {
  const t = getLocale();
  const toast = useToast();
  const [pinned, setPinned] = createSignal<string[]>(loadPinnedSessions());
  const [editingId, setEditingId] = createSignal<string | null>(null);
  const [archiveOpen, setArchiveOpen] = createSignal(false);
  const [archivedItems, setArchivedItems] = createSignal<SessionSummaryItem[]>([]);

  const commitRename = async (id: string, nextName: string) => {
    setEditingId(null);
    await renameSession(id, nextName);
    toast.showInfo(t.SESSION_RENAMED);
    await refresh();
  };

  const copyId = async (id: string) => {
    try {
      await navigator.clipboard.writeText(id);
      toast.showInfo(t.SESSION_ID_COPIED);
    } catch {
      toast.showError(t.CLIPBOARD_COPY_FAILED);
    }
  };

  const togglePin = (id: string) => {
    const next = togglePinId(pinned(), id);
    setPinned(next);
    savePinnedSessions(next);
  };

  const fork = async (id: string) => {
    const forkedId = await forkSession(id);
    toast.showInfo(t.SESSION_FORKED);
    await refresh();
    onSelect(forkedId);
  };

  const archive = async (id: string) => {
    await archiveSession(id);
    if (getSelected() === id) onSelect("");
    toast.showInfo(t.SESSION_ARCHIVED, {
      label: t.BTN_UNDO,
      onClick: () => void restore(id),
    });
    await refresh();
  };

  const openArchive = async () => {
    setArchivedItems(await fetchArchivedSessions());
    setArchiveOpen(true);
  };

  const restore = async (id: string) => {
    await restoreArchivedSession(id);
    toast.showInfo(t.SESSION_RESTORED);
    setArchivedItems(await fetchArchivedSessions());
    await refresh();
  };

  return {
    pinned, editingId, setEditingId, archiveOpen, setArchiveOpen, archivedItems,
    commitRename, copyId, togglePin, fork, archive, openArchive, restore,
  };
};
