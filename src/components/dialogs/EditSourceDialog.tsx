import { useEffect, useState } from "react";
import * as api from "../../api/commands";

interface Props {
  sourceId: number;
  onClose: () => void;
  onDone: () => Promise<void>;
}

export function EditSourceDialog({ sourceId, onClose, onDone }: Props) {
  const [serverUrl, setServerUrl] = useState("");
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [sourceType, setSourceType] = useState("");
  const [status, setStatus] = useState("");
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    (async () => {
      try {
        const detail = await api.getSourceDetail(sourceId);
        setServerUrl(detail.url);
        setUsername(detail.username);
        setPassword("");
        setSourceType(detail.source_type);
      } catch (e) {
        setStatus(String(e));
      }
    })();
  }, [sourceId]);

  const handleSave = async () => {
    if (!serverUrl.trim() || !username.trim() || !password.trim()) {
      setStatus("Please fill in all fields.");
      return;
    }
    setLoading(true);
    setStatus("Reconnecting...");
    try {
      if (sourceType === "GReader") {
        await api.editGreaderConnection(
          sourceId,
          serverUrl.trim(),
          username.trim(),
          password.trim()
        );
      } else if (sourceType === "Fever") {
        await api.editFeverConnection(
          sourceId,
          serverUrl.trim(),
          username.trim(),
          password.trim()
        );
      }
      await onDone();
    } catch (e) {
      setStatus(String(e));
      setLoading(false);
    }
  };

  const typeLabel =
    sourceType === "GReader"
      ? "GReader (FreshRSS)"
      : sourceType === "Fever"
        ? "Fever API"
        : "Direct URL";

  return (
    <div className="dialog-overlay" onClick={onClose}>
      <div className="dialog" onClick={(e) => e.stopPropagation()}>
        <div className="dialog-header">
          <h2>Edit Connection</h2>
          <button className="dialog-close" onClick={onClose}>
            &times;
          </button>
        </div>
        <div className="dialog-body">
          <p className="dialog-description">
            Edit {typeLabel} connection settings:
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
            placeholder="Enter new password / API Key"
            value={password}
            onChange={(e) => setPassword(e.target.value)}
            onKeyDown={(e) => e.key === "Enter" && handleSave()}
          />
          {status && <p className="dialog-status">{status}</p>}
          <div className="dialog-actions">
            <button
              className="btn-primary"
              onClick={handleSave}
              disabled={loading}
            >
              Save & Reconnect
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
