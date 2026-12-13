// Overlay/dialog visibility only. The active view lives in the URL
class UiStore {
  searchOpen = $state(false);
  settingsOpen = $state(false);
  customFolderOpen = $state(false);
}

export const ui = new UiStore();
