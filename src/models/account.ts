import {
  MicrosoftFriendPresenceStatus,
  PlayerType,
  PresetRole,
  SkinModel,
} from "@/enums/account";

export interface Texture {
  textureType: string;
  image: string;
  model: SkinModel;
  preset?: PresetRole;
}

// player (frontend display format)
export interface Player {
  id: string;
  name: string;
  uuid: string;
  avatar: Array<string>; // [face, hat]
  playerType: PlayerType;
  authAccount?: string;
  textures: Array<Texture>;
}

// player (backend storage format)
export interface PlayerInfo {
  id: string;
  name: string;
  uuid: string;
  playerType: PlayerType;
  authAccount: string;
  textures: Array<Texture>;
}

export interface DeviceAuthResponseInfo {
  userCode: string;
  verificationUri: string;
  interval?: number;
  expiresIn: number;
}

export interface MicrosoftFriend {
  profileId: PlayerInfo["uuid"];
  name: PlayerInfo["name"];
  avatar: Player["avatar"];
  status?: MicrosoftFriendPresenceStatus;
  invited?: boolean;
  lastUpdated?: string;
}

export interface MicrosoftFriendList {
  friends: Array<MicrosoftFriend>;
  incomingRequests: Array<MicrosoftFriend>;
  outgoingRequests: Array<MicrosoftFriend>;
}
