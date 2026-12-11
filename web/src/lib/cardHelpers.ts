import {
  BASE_URL,
  COST_TYPE_SPRITE_MAP,
  STATIC_DATA_API_ENDPOINT,
  TYPE_TAG_IMG_NAME_MAP,
} from "./constants";
import type {
  AllRawData,
  EntityRawData,
  NewItemsState,
  PlayCost,
  SkillRawData,
} from "./types";

export const isActionCard = (entry: { type: string }): boolean =>
  entry.type === "GCG_CARD_EVENT" ||
  entry.type === "GCG_CARD_MODIFY" ||
  entry.type === "GCG_CARD_ASSIST";

export const getVersionedActionCards = (
  entities: EntityRawData[],
  version: string,
  includeTalent = false,
): EntityRawData[] =>
  entities.filter(
    (entry) =>
      entry.sinceVersion === version &&
      (entry.shareId != null ||
        entry.tags.includes("GCG_TAG_ADVENTURE_PLACE")) &&
      (includeTalent || !entry.tags.includes("GCG_TAG_TALENT")),
  );

export function resolveAssetUrl(relPath: string): string {
  const clean = relPath.replace(/^\/+/, "");
  const base = BASE_URL.endsWith("/") ? BASE_URL : `${BASE_URL}/`;
  return `${base}${clean}`;
}

export const cardbackImageUrl = (cardbackId: string): string =>
  resolveAssetUrl(`assets/cardbacks/${cardbackId}.png`);

export const assetsImageUrl = (imageName: string): string =>
  `${STATIC_DATA_API_ENDPOINT}/image/raw/${imageName}`;

export const tagImageUrl = (tag: string): string | null => {
  const mapped = TYPE_TAG_IMG_NAME_MAP[tag];
  if (!mapped) return null;
  if (tag.startsWith("GCG_TAG_ELEMENT_")) {
    return resolveAssetUrl(`assets/tags/UI_Gcg_Buff_Common_${mapped}.png`);
  }
  return resolveAssetUrl(`assets/tags/UI_Gcg_Tag_${mapped}.png`);
};

export function buildNewItemsRawData(items: NewItemsState): AllRawData {
  const mapSkill = (skill: NewItemsState["characters"][number]["skills"][number]): SkillRawData => ({
    id: skill.id,
    type: skill.type,
    name: skill.name,
    rawDescription: skill.rawDescription,
    playCost: skill.playCost,
    icon: skill.icon ?? null,
    iconUrl: skill.iconUrl,
    hidden: false,
    englishName: "",
    description: "",
    keyMap: null,
    iconHash: null,
  });

  return {
    characters: items.characters.map((ch) => ({
      id: ch.id,
      name: ch.name,
      hp: ch.hp,
      maxEnergy: ch.maxEnergy,
      storyText: ch.storyText ?? null,
      cardFaceUrl: ch.cardFaceUrl,
      tags: [ch.elementTag, ch.weaponTag, ...ch.tags].filter(Boolean),
      skills: ch.skills.map(mapSkill),
      englishName: "",
      cardFace: "",
      icon: "",
      subElements: [],
      shareId: null,
      sinceVersion: null,
      storyTitle: null,
    })),
    entities: items.entities.map((ent) => ({
      id: ent.id,
      type: ent.type,
      name: ent.name,
      tags: ent.tags,
      playCost: ent.playCost,
      relatedCharacterId: ent.relatedCharacterId ?? null,
      rawDescription: ent.rawDescription,
      buffIcon: ent.buffIcon ?? null,
      buffIconUrl: ent.buffIconUrl,
      cardFaceUrl: ent.cardFaceUrl,
      skills: ent.skills.map(mapSkill),
      description: "",
      englishName: "",
      hidden: false,
      remainAfterDie: false,
      shownTokenName: null,
      shareId: null,
      sinceVersion: null,
      relatedCharacterTags: [],
      storyTitle: null,
      storyText: null,
      rawDynamicDescription: null,
      dynamicDescription: null,
      rawPlayingDescription: null,
      playingDescription: null,
      persistEffectType: null,
      hintType: null,
      buffType: null,
      shownToken: null,
      shownIcon: null,
      cardFace: null,
      buffIconHash: null,
    })),
    keywords: items.keywords.map((kw) => ({
      id: -Math.abs(kw.id),
      rawName: kw.name,
      name: kw.name,
      rawDescription: kw.rawDescription,
      description: "",
    })),
  };
}

function findDescriptionById(data: AllRawData, id: number): string | null {
  for (const ch of data.characters) {
    for (const sk of ch.skills) {
      if (sk.id === id) return sk.description || sk.rawDescription || null;
    }
  }
  for (const ent of data.entities) {
    if (ent.id === id) return ent.description || ent.rawDescription || null;
    for (const sk of ent.skills) {
      if (sk.id === id) return sk.description || sk.rawDescription || null;
    }
  }
  return null;
}

function findHpById(data: AllRawData, id: number): number | null {
  return data.characters.find((c) => c.id === id)?.hp ?? null;
}

function findPlayCostById(data: AllRawData, id: number): PlayCost[] | null {
  for (const ent of data.entities) {
    if (ent.id === id && isActionCard(ent)) return ent.playCost;
    for (const sk of ent.skills) {
      if (sk.id === id) return sk.playCost;
    }
  }
  for (const ch of data.characters) {
    for (const sk of ch.skills) {
      if (sk.id === id) return sk.playCost;
    }
  }
  return null;
}

function formatPlayCost(playCost: PlayCost[] | null): string | null {
  if (!playCost) return null;
  if (playCost.length === 0) {
    return `<b>0</b>${COST_TYPE_SPRITE_MAP.GCG_COST_DICE_SAME}`;
  }
  return playCost
    .map(({ type, count }) => `<b>${count}</b>${COST_TYPE_SPRITE_MAP[type] ?? ""}`)
    .join("");
}

export function findAdjustmentQueryValues(
  currentData: AllRawData,
  latestData: AllRawData | undefined,
  recordId: number,
  recordType: string,
): { oldData?: string; newData?: string } {
  if (recordType === "hp") {
    const newHp = findHpById(currentData, recordId);
    const oldHp = latestData ? findHpById(latestData, recordId) : null;
    return {
      oldData: oldHp !== null ? `<b>${oldHp}</b>` : undefined,
      newData: newHp !== null ? `<b>${newHp}</b>` : undefined,
    };
  }
  if (recordType === "cost") {
    const newCost = formatPlayCost(findPlayCostById(currentData, recordId));
    const oldCost = latestData
      ? formatPlayCost(findPlayCostById(latestData, recordId))
      : null;
    return {
      oldData: oldCost ?? undefined,
      newData: newCost ?? undefined,
    };
  }
  const newDesc = findDescriptionById(currentData, recordId);
  const oldDesc = latestData ? findDescriptionById(latestData, recordId) : null;
  return {
    oldData: oldDesc ?? undefined,
    newData: newDesc ?? undefined,
  };
}
