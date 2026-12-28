import { invoke } from "@tauri-apps/api/core";
import { MicrosoftFriendAction } from "@/enums/account";
import {
  DeviceAuthResponseInfo,
  MicrosoftFriendList,
  Player,
} from "@/models/account";
import { InvokeResponse } from "@/models/response";
import { responseHandler } from "@/utils/response";

/**
 * Service class for managing accounts, players, and authentication servers.
 */
export class AccountService {
  /**
   * RETRIEVE the list of players.
   * @returns {Promise<InvokeResponse<Player[]>>}
   */
  @responseHandler("account")
  static async retrievePlayerList(): Promise<InvokeResponse<Player[]>> {
    return await invoke("retrieve_player_list");
  }

  @responseHandler("account")
  static async fetchOAuthCode(
    serverType: "microsoft"
  ): Promise<InvokeResponse<DeviceAuthResponseInfo>> {
    return await invoke("fetch_oauth_code", {
      serverType,
    });
  }
  @responseHandler("account")
  static async addPlayerOAuth(
    serverType: "microsoft",
    authInfo: DeviceAuthResponseInfo
  ): Promise<InvokeResponse<void>> {
    return await invoke("add_player_oauth", {
      serverType,
      authInfo,
    });
  }

  /**
   * RE-LOGIN a player using Microsoft OAuth.
   * @param {string} playerId - The player ID of the player to be re-logged in.
   * @param {DeviceAuthResponseInfo} authInfo - The authentication information (code and verification URI).
   * @returns {Promise<InvokeResponse<void>>}
   */
  @responseHandler("account")
  static async reloginPlayerOAuth(
    playerId: string,
    authInfo: DeviceAuthResponseInfo
  ): Promise<InvokeResponse<void>> {
    return await invoke("relogin_player_oauth", { playerId, authInfo });
  }

  /**
   * CANCEL the OAuth process.
   * @returns {Promise<InvokeResponse<void>>}
   */
  @responseHandler("account")
  static async cancelOAuth(): Promise<InvokeResponse<void>> {
    return await invoke("cancel_oauth");
  }
  /**
   * DELETE a player by player ID.
   * @param {string} playerId - The player ID of the player to be deleted.
   * @returns {Promise<InvokeResponse<void>>}
   */
  @responseHandler("account")
  static async deletePlayer(playerId: string): Promise<InvokeResponse<void>> {
    return await invoke("delete_player", { playerId });
  }

  /**
   * REFRESH a player (3rd-party or Microsoft) by player ID.
   * @param {string} playerId - The player ID of the player to be refreshed.
   * @returns {Promise<InvokeResponse<void>>}
   */
  @responseHandler("account")
  static async refreshPlayer(playerId: string): Promise<InvokeResponse<void>> {
    return await invoke("refresh_player", { playerId });
  }

  /**
   * RETRIEVE the Microsoft friend list of the current player.
   * @param {string} curPlayerId - The current Microsoft player ID.
   * @returns {Promise<InvokeResponse<MicrosoftFriendList>>}
   */
  @responseHandler("account")
  static async retrieveMicrosoftFriendList(
    curPlayerId: string
  ): Promise<InvokeResponse<MicrosoftFriendList>> {
    return await invoke("retrieve_microsoft_friend_list", {
      curPlayerId,
    });
  }

  /**
   * UPDATE the Microsoft friend relationship for the current player.
   * @param {string} curPlayerId - The current Microsoft player ID.
   * @param {string} [tgtPlayerName] - (Optional) The target player name. For Add, at least one of name/uuid should be provided.
   * @param {string} [tgtPlayerUuid] - (Optional) The target player UUID.
   * For Remove / Accept / Decline / Revoke, uuid is required.
   * @param {MicrosoftFriendAction} action - The friend action to perform.
   * @returns {Promise<InvokeResponse<MicrosoftFriendList>>}
   */
  @responseHandler("account")
  static async updateMicrosoftFriend(
    curPlayerId: string,
    tgtPlayerName: string | undefined,
    tgtPlayerUuid: string | undefined,
    action: MicrosoftFriendAction
  ): Promise<InvokeResponse<MicrosoftFriendList>> {
    return await invoke("update_microsoft_friend", {
      curPlayerId,
      tgtPlayerName,
      tgtPlayerUuid,
      action,
    });
  }
}
