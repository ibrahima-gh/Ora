import { useState } from "react";
import { convertFileSrc, invoke } from "@tauri-apps/api/core";

function App() {
  const [recording, setRecording] = useState(false);
  const [file, setFile] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  async function toggle() {
    setError(null);
    try {
      if (recording) {
        setFile(await invoke<string>("stop_recording"));
      } else {
        await invoke("start_recording");
      }
      setRecording(!recording);
    } catch (e) {
      setError(String(e));
      setRecording(false);
    }
  }

  return (
    <main className="flex h-screen flex-col items-center justify-center gap-6 bg-white p-6 dark:bg-neutral-950 dark:text-neutral-100">
      <button
        onClick={toggle}
        className={`rounded-full px-8 py-3 font-medium text-white transition ${
          recording ? "bg-red-500 hover:bg-red-600" : "bg-neutral-900 hover:bg-neutral-700"
        }`}
      >
        {recording ? "Arrêter" : "Enregistrer"}
      </button>

      {file && <audio key={file} controls src={convertFileSrc(file)} className="w-full" />}
      {error && <p className="text-sm text-red-500">{error}</p>}
    </main>
  );
}

export default App;
