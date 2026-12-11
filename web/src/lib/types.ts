export type Language = "CHS" | "EN";

export type Version =
  | `v${number}.${number}.${number}${"" | `-${string}`}`
  | "latest"
  | "beta";

export const VERSION_REGEX = /^(v\d+\.\d+\.\d+(?:-[\w.-]+)?|latest|beta)$/;

export type RenderMode =
  | "character"
  | "singleActionCard"
  | "versionedActionCards"
  | "balanceAdjustment";

export type RenderFormat = "png" | "jpeg" | "webp";

export interface PlayCost {
  type: string;
  count: number;
}

export interface SkillRawData {
  id: number;
  type: string;
  name: string;
  englishName?: string;
  rawDescription: string;
  description: string;
  playCost: PlayCost[];
  hidden?: boolean;
  keyMap?: Record<string, unknown> | null;
  iconHash?: string | null;
  icon?: string | null;
  iconUrl?: string;
}

export interface CharacterRawData {
  id: number;
  shareId?: number | null;
  sinceVersion?: string | null;
  name: string;
  englishName?: string;
  tags: string[];
  subElements?: string[];
  storyTitle?: string | null;
  storyText?: string | null;
  skills: SkillRawData[];
  hp: number;
  maxEnergy: number;
  cardFace: string;
  icon: string;
  cardFaceUrl?: string;
  iconUrl?: string;
}

export interface EntityRawData {
  id: number;
  type: string;
  name: string;
  englishName?: string;
  tags: string[];
  skills: SkillRawData[];
  playCost: PlayCost[];
  rawDescription: string;
  description: string;
  hidden?: boolean;
  remainAfterDie?: boolean;
  shareId?: number | null;
  sinceVersion?: string | null;
  relatedCharacterId?: number | null;
  relatedCharacterTags?: string[];
  storyTitle?: string | null;
  storyText?: string | null;
  rawDynamicDescription?: string | null;
  dynamicDescription?: string | null;
  rawPlayingDescription?: string | null;
  playingDescription?: string | null;
  persistEffectType?: string | null;
  hintType?: string | null;
  buffType?: string | null;
  shownToken?: string | null;
  shownTokenName?: string | null;
  shownIcon?: string | null;
  cardFace?: string | null;
  buffIcon?: string | null;
  buffIconHash?: string | null;
  cardFaceUrl?: string;
  buffIconUrl?: string;
}

export interface KeywordRawData {
  id: number;
  rawName?: string;
  name: string;
  rawDescription: string;
  description: string;
}

export interface AllRawData {
  keywords: KeywordRawData[];
  characters: CharacterRawData[];
  entities: EntityRawData[];
}

export interface StaticDataMetadata {
  latestVersion: Version;
  availableVersions: Version[];
}

export interface CodeAnalyzerResult {
  id: number;
  dependencies: number[];
  code: string;
}

export type AdjustmentSubject =
  | "self"
  | "normalAttack"
  | "elementalSkill"
  | "elementalBurst"
  | "passiveSkill"
  | "prepareSkill"
  | "talent"
  | "technique"
  | "techniqueCard"
  | "summon"
  | "status"
  | "combatStatus"
  | "relatedCard";

export type AdjustmentType =
  | "hp"
  | "cost"
  | "effect"
  | "damage"
  | "usage"
  | "duration";

export interface AdjustmentRecord {
  id: string | number;
  subject: AdjustmentSubject;
  type: AdjustmentType;
  oldData: string;
  newData: string;
}

export interface AdjustmentData {
  id: string | number;
  offset: number;
  adjustment: AdjustmentRecord[];
}

export interface NewSkillData {
  id: number;
  type: string;
  name: string;
  rawDescription: string;
  playCost: PlayCost[];
  icon?: string;
  iconUrl?: string;
}

export interface NewCharacterData {
  id: number;
  name: string;
  hp: number;
  maxEnergy: number;
  elementTag: string;
  weaponTag: string;
  tags: string[];
  storyText?: string;
  skills: NewSkillData[];
  cardFaceUrl: string;
}

export interface NewEntityData {
  id: number;
  type: string;
  name: string;
  tags: string[];
  skills: NewSkillData[];
  playCost: PlayCost[];
  relatedCharacterId?: number | null;
  rawDescription: string;
  buffIcon?: string;
  buffIconUrl?: string;
  cardFaceUrl?: string;
}

export interface NewKeywordData {
  id: number;
  name: string;
  rawDescription: string;
}

export interface NewItemsState {
  characters: NewCharacterData[];
  entities: NewEntityData[];
  keywords: NewKeywordData[];
}

export interface GeneralConfig {
  mode: RenderMode;
  characterId: number;
  actionCardId: number;
  version: Version;
  language: Language;
  authorName: string;
  authorImageUrl: string;
  mirroredLayout: boolean;
  cardbackImage: string;
  displayId: boolean;
  displayStory: boolean;
  watermarkText: string;
  debug: boolean;
  includeTalent: boolean;
}

export interface StudioConfig {
  general: GeneralConfig;
  newItems: NewItemsState;
  adjustments: AdjustmentData[];
  versionedActionCardSelection: boolean[];
}

export interface WasmRenderOptionsPayload {
  mode: RenderMode;
  characterId: number;
  actionCardId: number;
  version: string;
  language: Language;
  cardbackImage: string;
  authorName?: string;
  authorImageUrl?: string;
  displayId: boolean;
  displayStory: boolean;
  mirroredLayout: boolean;
  debug: boolean;
  renderFormat: RenderFormat;
  renderQuality: number;
  watermarkText?: string;
  includeTalent: boolean;
  versionedActionCardSelection?: boolean[];
  adjustments: AdjustmentData[];
}
