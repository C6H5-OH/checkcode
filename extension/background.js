// Connects to Tauri desktop app via local WebSocket and forwards codes to content scripts
const TAURI_WS_URL = "ws://127.0.0.1:17321";
let ws = null;
let reconnectTimer = null;

function connect() {
  ws = new WebSocket(TAURI_WS_URL);

  ws.onopen = () => {
    console.log("[CheckCode] Connected to Tauri bridge");
    if (reconnectTimer) {
      clearTimeout(reconnectTimer);
      reconnectTimer = null;
    }
  };

  ws.onmessage = (event) => {
    try {
      const msg = JSON.parse(event.data);
      if (msg.type === "code" && msg.code) {
        forwardToActiveTab(msg.code);
      }
    } catch (e) {
      console.error("[CheckCode] Failed to parse message:", e);
    }
  };

  ws.onclose = () => {
    console.log("[CheckCode] Disconnected from Tauri bridge, reconnecting...");
    reconnectTimer = setTimeout(connect, 3000);
  };

  ws.onerror = () => {
    ws.close();
  };
}

function forwardToActiveTab(code) {
  chrome.tabs.query({ active: true, currentWindow: true }, (tabs) => {
    if (tabs[0]?.id) {
      chrome.tabs.sendMessage(tabs[0].id, { type: "fill_code", code }, (response) => {
        if (chrome.runtime.lastError) {
          console.log("[CheckCode] Could not reach content script:", chrome.runtime.lastError.message);
        } else if (response?.success) {
          console.log("[CheckCode] Code filled successfully");
        }
      });
    }
  });
}

connect();
