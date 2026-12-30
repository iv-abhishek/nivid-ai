import { invoke } from "@tauri-apps/api/core";
import { StrictMode, useEffect, useState } from "react";
import { createRoot } from "react-dom/client";

/** The trial of TASK-017: one page that shows that the window, the engine and the storage work together. */
function Trial() {
  const [text, setText] = useState("Starting…");
  useEffect(() => {
    invoke<string>("trial")
      .then(setText)
      .catch((e: unknown) => setText(String(e)));
  }, []);
  return (
    <main>
      <h1>Nivid AI</h1>
      <p>{text}</p>
    </main>
  );
}

const root = document.getElementById("root");
if (root) {
  createRoot(root).render(
    <StrictMode>
      <Trial />
    </StrictMode>,
  );
}
