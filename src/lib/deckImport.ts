import { renderPdfToEphemeralSlides } from "./pdf";
import { presentationApi } from "./presentationApi";
import type { ProjectionSnapshot } from "./types";

function stemOf(path: string): string {
  const base = path.split(/[/\\]/).pop() ?? "Presentation";
  return base.replace(/\.[^.]+$/, "") || "Presentation";
}

export async function importPresentationFiles(
  paths: string[],
  addToSchedule: boolean,
  onStatus?: (msg: string) => void,
): Promise<ProjectionSnapshot | null> {
  if (paths.length === 0) return null;
  let latest: ProjectionSnapshot | null = null;
  const mediaPaths: string[] = [];

  for (const path of paths) {
    const lower = path.toLowerCase();
    if (lower.endsWith(".pdf")) {
      const name = stemOf(path);
      const rendered = await renderPdfToEphemeralSlides(path, (pg, tot) => {
        onStatus?.(`Rendering "${name}" (${pg}/${tot})…`);
      });
      onStatus?.(`Saving "${name}" to Decks library…`);
      latest = await presentationApi.savePdfDeckToLibrary(
        rendered.deckId,
        rendered.title,
        rendered.slideMediaIds,
        addToSchedule,
      );
    } else if (lower.endsWith(".pptx")) {
      onStatus?.(`Importing PowerPoint "${stemOf(path)}"…`);
      latest = await presentationApi.importPptxDeck(path, addToSchedule);
    } else if (lower.endsWith(".key")) {
      onStatus?.(`Exporting Apple Keynote "${stemOf(path)}"…`);
      latest = await presentationApi.importKeynoteDeck(path, addToSchedule);
    } else if (lower.endsWith(".html") || lower.endsWith(".htm")) {
      const name = stemOf(path);
      onStatus?.(`Importing HTML slide "${name}"…`);
      latest = await presentationApi.createHtmlSlideDeck(name, `live://html/file:${path}`, addToSchedule, false);
    } else {
      mediaPaths.push(path);
    }
  }

  if (mediaPaths.length > 0) {
    onStatus?.(`Adding ${mediaPaths.length} media slide(s) to Deck…`);
    latest = await presentationApi.importDeckMediaFiles(mediaPaths, addToSchedule);
  }

  return latest;
}
