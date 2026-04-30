import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

// get DOM elements
const pathInput = document.getElementById("song-path") as HTMLInputElement;
const playButton = document.getElementById("btn-load") as HTMLButtonElement;
const textState = document.getElementById("state") as HTMLParagraphElement;
const textTime = document.getElementById("tiempo") as HTMLParagraphElement;

function formatearTiempo(segundosTotales: number): string {
  const minutos = Math.floor(segundosTotales / 60).toString().padStart(2, "0");
  const segundos = (segundosTotales % 60).toString().padStart(2, "0");
  return `${minutos}:${segundos}`;
}

listen<[number, number]>("progress_update", (evento) => {
  const [actual, total] = evento.payload;
  textTime.innerText = `${formatearTiempo(actual)} / ${formatearTiempo(total)}`;
});

// add event listener to the play button
playButton.addEventListener("click", async () => {
  const path = pathInput.value.trim();

  if (!path) {
    textState.innerText = "Please enter a valid path.";
    return;
  }

  textState.innerText = "Loading...";

  try {
    // invoke the Rust function to play the song
    const response = await invoke<string>("play_song", { songPath: path });

    // display the response from Rust
    textState.innerText = response;
  } catch (error) {
    console.error("Error invoking Rust function:", error);
    textState.innerText = `Failed to play the song. ${error}`;
  }
})