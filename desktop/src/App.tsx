import { useState, useEffect } from "react";
import { listen } from "@tauri-apps/api/event";

interface CodePayload {
  code: string;
  sender: string;
  timestamp: number;
}

export default function App() {
  const [deviceId, setDeviceId] = useState<string>("");
  const [paired, setPaired] = useState(false);
  const [pairingCode, setPairingCode] = useState("");
  const [history, setHistory] = useState<CodePayload[]>([]);
  const [status, setStatus] = useState("Connecting...");

  useEffect(() => {
    const unlisten = Promise.all([
      listen<string>("registered", (e) => {
        setDeviceId(e.payload);
        setStatus("Connected - waiting for pair");
      }),
      listen<string>("paired", () => {
        setPaired(true);
        setStatus("Paired & listening");
      }),
      listen<CodePayload>("code-received", (e) => {
        setHistory((prev) => [e.payload, ...prev].slice(0, 50));
        setStatus(`Last code: ${e.payload.code}`);
      }),
      listen<string>("error", (e) => {
        setStatus(`Error: ${e.payload}`);
      }),
    ]);

    return () => {
      unlisten.then((fns) => fns.forEach((fn) => fn()));
    };
  }, []);

  return (
    <div style={{ padding: 24, fontFamily: "system-ui, sans-serif" }}>
      <h1 style={{ margin: 0, marginBottom: 4 }}>CheckCode</h1>
      <p style={{ color: "#666", marginTop: 0, marginBottom: 20 }}>
        Verification Code Relay
      </p>

      <div
        style={{
          padding: 12,
          borderRadius: 8,
          background: paired ? "#d4edda" : "#fff3cd",
          marginBottom: 20,
        }}
      >
        <strong>Status:</strong> {status}
      </div>

      {!paired && (
        <div style={{ marginBottom: 20 }}>
          <label style={{ display: "block", marginBottom: 4, fontWeight: 500 }}>
            Pairing Code (from desktop)
          </label>
          <input
            value={pairingCode}
            onChange={(e) => setPairingCode(e.target.value)}
            placeholder="Enter 6-digit code"
            style={{
              padding: "8px 12px",
              borderRadius: 6,
              border: "1px solid #ccc",
              width: "100%",
              boxSizing: "border-box",
              fontSize: 16,
            }}
          />
          <button
            disabled={pairingCode.length < 4}
            style={{
              marginTop: 8,
              padding: "8px 16px",
              borderRadius: 6,
              border: "none",
              background: pairingCode.length >= 4 ? "#0066cc" : "#ccc",
              color: "white",
              cursor: pairingCode.length >= 4 ? "pointer" : "default",
              width: "100%",
              fontSize: 14,
            }}
          >
            Pair
          </button>
        </div>
      )}

      {paired && (
        <div>
          <h3 style={{ marginBottom: 8 }}>Recent Codes</h3>
          {history.length === 0 ? (
            <p style={{ color: "#999" }}>No codes received yet</p>
          ) : (
            <div style={{ display: "flex", flexDirection: "column", gap: 8 }}>
              {history.map((item, i) => (
                <div
                  key={i}
                  style={{
                    padding: 12,
                    borderRadius: 8,
                    background: "#f5f5f5",
                    display: "flex",
                    justifyContent: "space-between",
                    alignItems: "center",
                  }}
                >
                  <div>
                    <div style={{ fontSize: 20, fontWeight: "bold", letterSpacing: 2 }}>
                      {item.code}
                    </div>
                    <div style={{ fontSize: 12, color: "#666" }}>
                      From: {item.sender}
                    </div>
                  </div>
                  <div style={{ fontSize: 12, color: "#999" }}>
                    {new Date(item.timestamp).toLocaleTimeString()}
                  </div>
                </div>
              ))}
            </div>
          )}
        </div>
      )}
    </div>
  );
}
