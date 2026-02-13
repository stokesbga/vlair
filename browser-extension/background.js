// Vlair Password Manager — Background Service Worker / Script
// Bridges the browser extension (popup + content scripts) with the native messaging host.

const HOST_NAME = "com.vlair.host";
const TIMEOUT_MS = 10000;

// Use browser API (Firefox) or chrome API
const api = typeof browser !== "undefined" ? browser : chrome;

let port = null;
let pendingRequests = new Map();
let requestCounter = 0;

function ensureConnected() {
  if (port) return true;

  try {
    port = api.runtime.connectNative(HOST_NAME);

    port.onMessage.addListener((msg) => {
      // Route response back via the _requestId field
      if (msg._requestId !== undefined && pendingRequests.has(msg._requestId)) {
        const { resolve } = pendingRequests.get(msg._requestId);
        pendingRequests.delete(msg._requestId);
        resolve(msg);
      }
    });

    port.onDisconnect.addListener(() => {
      const error = api.runtime.lastError?.message || "Disconnected";
      // Reject all pending requests
      for (const [, { reject }] of pendingRequests) {
        reject(new Error(error));
      }
      pendingRequests.clear();
      port = null;
    });

    return true;
  } catch (e) {
    port = null;
    return false;
  }
}

function sendNativeMessage(request) {
  return new Promise((resolve, reject) => {
    if (!ensureConnected()) {
      reject(new Error("Failed to connect to Vlair native host"));
      return;
    }

    const id = ++requestCounter;
    request._requestId = id;
    pendingRequests.set(id, { resolve, reject });

    port.postMessage(request);

    // Timeout to prevent hanging
    setTimeout(() => {
      if (pendingRequests.has(id)) {
        pendingRequests.delete(id);
        reject(new Error("Request timed out"));
      }
    }, TIMEOUT_MS);
  });
}

// Listen for messages from popup and content scripts
api.runtime.onMessage.addListener((msg, sender, sendResponse) => {
  if (msg.action === "native_request") {
    sendNativeMessage(msg.request)
      .then((response) => sendResponse(response))
      .catch((err) => sendResponse({ ok: false, error: err.message }));
    return true; // Keep message channel open for async response
  }

  if (msg.action === "fill_active_tab") {
    // Forward fill command to the active tab's content script
    api.tabs.query({ active: true, currentWindow: true }, (tabs) => {
      if (tabs.length > 0) {
        api.tabs.sendMessage(
          tabs[0].id,
          {
            action: "fill_credentials",
            username: msg.username,
            password: msg.password,
          },
          (response) => sendResponse(response || { ok: false, error: "No response from content script" })
        );
      } else {
        sendResponse({ ok: false, error: "No active tab" });
      }
    });
    return true;
  }
});
