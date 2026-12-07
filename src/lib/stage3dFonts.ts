import inter500 from "@fontsource/inter/files/inter-latin-500-normal.woff?url";
import inter700 from "@fontsource/inter/files/inter-latin-700-normal.woff?url";
import merri400 from "@fontsource/merriweather/files/merriweather-latin-400-normal.woff?url";
import merri700 from "@fontsource/merriweather/files/merriweather-latin-700-normal.woff?url";
import mont500 from "@fontsource/montserrat/files/montserrat-latin-500-normal.woff?url";
import mont700 from "@fontsource/montserrat/files/montserrat-latin-700-normal.woff?url";
import oswald500 from "@fontsource/oswald/files/oswald-latin-500-normal.woff?url";
import oswald700 from "@fontsource/oswald/files/oswald-latin-700-normal.woff?url";

function toAbsoluteUrl(url: string): string {
  if (typeof window === "undefined") return url;
  try {
    return new URL(url, window.location.href).href;
  } catch {
    return url;
  }
}

export function resolve3dFontUrl(family: string, weight: number): string {
  const bold = weight >= 600;
  let raw: string;
  if (family === "geometric") raw = bold ? mont700 : mont500;
  else if (family === "serif") raw = bold ? merri700 : merri400;
  else if (family === "condensed") raw = bold ? oswald700 : oswald500;
  else raw = bold ? inter700 : inter500;
  return toAbsoluteUrl(raw);
}
