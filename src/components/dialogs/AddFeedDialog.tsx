import { useState } from "react";
import * as api from "../../api/commands";

interface Props {
  onClose: () => void;
  onDone: () => Promise<void>;
}

export function AddFeedDialog({ onClose, onDone }: Props) {
  const [tab, setTab] = useState<"url" | "greader" | "fever">("url");
  const [url, setUrl] = useState("");
  const [serverUrl, setServerUrl] = useState("");
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [status, setStatus] = useState("");
  const [loading, setLoading] = useState(false);

  const handleAddUrl = async () => {
    if (!url.trim()) {
      setStatus("Please enter a URL.");
      return;
    }
    setLoading(true);
    setStatus("Fetching feed...");
    try {
      await api.addFeedByUrl(url.trim());
      await onDone();
      onClose();
    } catch (e) {
      setStatus(String(e));
    } finally {
      setLoading(false);
    }
  };

  const handleConnect = async () => {
    if (!serverUrl.trim() || !username.trim() || !password.trim()) {
      setStatus("Please fill in all fields.");
      return;
    }
    setLoading(true);
    setStatus("Connecting...");
    try {
      if (tab === "greader") {
        await api.connectGreaderServer(
          serverUrl.trim(),
          username.trim(),
          password.trim()
        );
      } else {
        await api.connectFeverServer(
          serverUrl.trim(),
          username.trim(),
          password.trim()
        );
      }
      await onDone();
      onClose();
    } catch (e) {
      setStatus(String(e));
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="dialog-overlay" onClick={onClose}>
      <div className="dialog" onClick={(e) => e.stopPropagation()}>
        <div className="dialog-header">
          <h2>Add Feed</h2>
          <button className="dialog-close" onClick={onClose}>
            &times;
          </button>
        </div>

        <div className="dialog-tabs">
          <button
            className={tab === "url" ? "active" : ""}
            onClick={() => {
              setTab("url");
              setStatus("");
            }}
          >
            Feed URL
          </button>
          <button
            className={tab === "greader" ? "active" : ""}
            onClick={() => {
              setTab("greader");
              setStatus("");
            }}
          >
            GReader
          </button>
          <button
            className={tab === "fever" ? "active" : ""}
            onClick={() => {
              setTab("fever");
              setStatus("");
            }}
          >
            Fever
          </button>
        </div>

        <div className="dialog-body">
          {tab === "url" ? (
            <>
              <p className="dialog-description">
                Enter the URL of an RSS or Atom feed:
              </p>
              <input
                type="text"
                className="dialog-input"
                placeholder="Feed URL"
                value={url}
                onChange={(e) => setUrl(e.target.value)}
                onKeyDown={(e) => e.key === "Enter" && handleAddUrl()}
              />
              {status && <p className="dialog-status">{status}</p>}
              <div className="dialog-actions">
                <button
                  className="btn-primary"
                  onClick={handleAddUrl}
                  disabled={loading}
                >
                  Add Feed
                </button>
              </div>
            </>
          ) : (
            <>
              <p className="dialog-description">
                Connect to a{" "}
                {tab === "greader" ? "GReader (FreshRSS)" : "Fever API"} server:
              </p>
              <input
                type="text"
                className="dialog-input"
                placeholder="Server URL"
                value={serverUrl}
                onChange={(e) => setServerUrl(e.target.value)}
              />
              <input
                type="text"
                className="dialog-input"
                placeholder="Username"
                value={username}
                onChange={(e) => setUsername(e.target.value)}
              />
              <input
                type="password"
                className="dialog-input"
                placeholder="Password / API Key"
                value={password}
                onChange={(e) => setPassword(e.target.value)}
                onKeyDown={(e) => e.key === "Enter" && handleConnect()}
              />
              {status && <p className="dialog-status">{status}</p>}
              <div className="dialog-actions">
                <button
                  className="btn-primary"
                  onClick={handleConnect}
                  disabled={loading}
                >
                  Connect
                </button>
              </div>
            </>
          )}
        </div>
      </div>
    </div>
  );
}
