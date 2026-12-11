/// <reference types="vite/client" />

import type { AllRawData, AdjustmentData, CodeAnalyzerResult, Language, RenderFormat, RenderMode, Version } from "./lib/types";

export interface LegacyRenderAppOption {
  mode: RenderMode;
  characterId?: number;
  actionCardId?: number;
  version: Version;
  language: Language;
  authorName?: string;
  authorImageUrl?: string;
  data: AllRawData;
  mirroredLayout?: boolean;
  cardbackImage: string;
  displayId?: boolean;
  displayStory?: boolean;
  watermarkText?: string;
  adjustments?: AdjustmentData[];
  versionedActionCardSelection?: boolean[];
  debug?: boolean;
  includeTalent?: boolean;
  codeAnalyzerResults?: CodeAnalyzerResult[];
  render?: {
    format?: RenderFormat;
    quality?: number;
  };
}

declare global {
  interface Window {
    renderCardImage?: (data: LegacyRenderAppOption) => Promise<string>;
  }
}

export {};
