import { t } from "i18next";
import { Player } from "@/models/account";

export function isUuidValid(uuid: string) {
  return /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(
    uuid
  );
}

export const generatePlayerDesc = (player: Player, _detailed: boolean) =>
  t(`Enums.playerTypes.${player.playerType}`);
