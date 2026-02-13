// Vlair Password Manager — Popup Script
// Provides the UI for unlocking the vault, searching entries, and triggering autofill.

const api = typeof browser !== "undefined" ? browser : chrome;

// DOM elements
const lockedView = document.getElementById("locked-view");
const unlockedView = document.getElementById("unlocked-view");
const masterPasswordInput = document.getElementById("master-password");
const unlockBtn = document.getElementById("unlock-btn");
const lockBtn = document.getElementById("lock-btn");
const searchInput = document.getElementById("search-input");
const entriesList = document.getElementById("entries-list");
const noResults = document.getElementById("no-results");
const errorMsg = document.getElementById("error-msg");
const statusMsg = document.getElementById("status-msg");

// Send a request to the native host via the background script
function nativeRequest(request) {
  return new Promise((resolve) => {
    api.runtime.sendMessage(
      { action: "native_request", request },
      (response) => resolve(response || { ok: false, error: "No response" })
    );
  });
}

// Fill credentials in the active tab
function fillCredentials(username, password) {
  return new Promise((resolve) => {
    api.runtime.sendMessage(
      { action: "fill_active_tab", username, password },
      (response) => resolve(response || { ok: false, error: "No response" })
    );
  });
}

function showError(msg) {
  errorMsg.textContent = msg;
  errorMsg.classList.remove("hidden");
}

function hideError() {
  errorMsg.classList.add("hidden");
}

function showStatus(msg) {
  statusMsg.textContent = msg;
  statusMsg.classList.remove("hidden");
  setTimeout(() => statusMsg.classList.add("hidden"), 2000);
}

function showLocked() {
  lockedView.classList.remove("hidden");
  unlockedView.classList.add("hidden");
  masterPasswordInput.value = "";
  masterPasswordInput.focus();
}

function showUnlocked() {
  lockedView.classList.add("hidden");
  unlockedView.classList.remove("hidden");
  searchInput.focus();
  // Auto-search based on current tab URL
  autoSearch();
}

async function autoSearch() {
  // Get the current tab's hostname and search for matching entries
  const tabs = await new Promise((resolve) =>
    api.tabs.query({ active: true, currentWindow: true }, resolve)
  );

  if (tabs.length > 0) {
    try {
      const url = new URL(tabs[0].url);
      searchInput.value = url.hostname;
      await doSearch(url.hostname);
    } catch {
      await doSearch("");
    }
  }
}

async function doSearch(query) {
  const response = await nativeRequest({ cmd: "search", query });
  entriesList.innerHTML = "";

  if (!response.ok) {
    showError(response.error || "Search failed");
    return;
  }

  const entries = response.entries || [];
  if (entries.length === 0) {
    noResults.classList.remove("hidden");
    return;
  }

  noResults.classList.add("hidden");

  for (const entry of entries) {
    const item = document.createElement("div");
    item.className = "entry-item";
    item.innerHTML = `
      <div class="entry-title">${escapeHtml(entry.title)}</div>
      <div class="entry-url">${escapeHtml(entry.url)}</div>
    `;
    item.addEventListener("click", () => handleEntryClick(entry.id));
    entriesList.appendChild(item);
  }
}

async function handleEntryClick(entryId) {
  const response = await nativeRequest({ cmd: "get_credentials", id: entryId });
  if (!response.ok) {
    showError(response.error || "Failed to get credentials");
    return;
  }

  const fillResult = await fillCredentials(response.username, response.password);
  if (fillResult.ok) {
    showStatus("Credentials filled!");
    // Close popup after a short delay
    setTimeout(() => window.close(), 500);
  } else {
    showStatus("Filled (no form detected)");
  }
}

function escapeHtml(text) {
  const div = document.createElement("div");
  div.textContent = text;
  return div.innerHTML;
}

// Event listeners
unlockBtn.addEventListener("click", async () => {
  hideError();
  const password = masterPasswordInput.value;
  if (!password) {
    showError("Enter your master password");
    return;
  }

  const response = await nativeRequest({ cmd: "unlock", password });
  if (response.ok) {
    showUnlocked();
  } else {
    showError(response.error || "Unlock failed");
    masterPasswordInput.value = "";
    masterPasswordInput.focus();
  }
});

masterPasswordInput.addEventListener("keydown", (e) => {
  if (e.key === "Enter") unlockBtn.click();
});

lockBtn.addEventListener("click", async () => {
  await nativeRequest({ cmd: "lock" });
  showLocked();
});

let searchTimeout;
searchInput.addEventListener("input", () => {
  clearTimeout(searchTimeout);
  searchTimeout = setTimeout(() => doSearch(searchInput.value), 200);
});

// On popup open, check vault status
(async () => {
  const response = await nativeRequest({ cmd: "status" });
  if (response.ok && response.status === "unlocked") {
    showUnlocked();
  } else {
    showLocked();
  }
})();
