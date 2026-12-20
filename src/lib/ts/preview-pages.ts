import type { PageSize } from "./api";
import { safeSvg } from "./safe-svg";

export interface PreparedPage {
  svg: string;
  size: PageSize | null;
}

const PIXELS_PER_UNIT: Record<string, number> = { pt: 96 / 72, px: 1, "": 1 };

export function pageSize(svg: string): PageSize | null {
  const rootTag = svg.slice(0, svg.indexOf(">") + 1);
  const widthMatch = /\swidth="([\d.]+)(pt|px)?"/.exec(rootTag);
  const heightMatch = /\sheight="([\d.]+)(pt|px)?"/.exec(rootTag);
  if (!widthMatch || !heightMatch) return null;
  const width = parseFloat(widthMatch[1]) * PIXELS_PER_UNIT[widthMatch[2] ?? ""];
  const height = parseFloat(heightMatch[1]) * PIXELS_PER_UNIT[heightMatch[2] ?? ""];
  return width > 0 && height > 0 ? { width, height } : null;
}

export function sizesFromPoints(sizes: ([number, number] | null)[]): (PageSize | null)[] {
  return sizes.map((size) => (size ? { width: size[0] * PIXELS_PER_UNIT.pt, height: size[1] * PIXELS_PER_UNIT.pt } : null));
}

export class PreviewPageCache {
  private prepared = new Map<string, PreparedPage>();

  hasAll(rawPages: string[]) {
    return rawPages.every((raw) => !raw || this.prepared.has(raw));
  }

  prepareSome(rawPages: string[], hasTime: () => boolean) {
    let preparedCount = 0;
    for (const raw of rawPages) {
      if (!raw || this.prepared.has(raw)) continue;
      if (preparedCount > 0 && !hasTime()) break;
      this.prepare(raw);
      preparedCount++;
    }
    return preparedCount;
  }

  show(rawPages: string[], sizes: (PageSize | null)[], isNear: (pageNumber: number) => boolean, previous: PreparedPage[]): PreparedPage[] {
    const shown = rawPages.map((raw, index) => {
      if (raw && (this.prepared.has(raw) || isNear(index + 1))) return this.prepare(raw);
      return { svg: raw ? (previous[index]?.svg ?? "") : "", size: sizes[index] ?? pageSize(raw) };
    });
    const current = new Set(rawPages);
    for (const raw of this.prepared.keys()) {
      if (!current.has(raw)) this.prepared.delete(raw);
    }
    return shown;
  }

  private prepare(raw: string): PreparedPage {
    let page = this.prepared.get(raw);
    if (!page) {
      page = { svg: safeSvg(raw), size: pageSize(raw) };
      this.prepared.set(raw, page);
    }
    return page;
  }
}
