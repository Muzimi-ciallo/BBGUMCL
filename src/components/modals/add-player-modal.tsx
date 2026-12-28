import {
  Alert,
  AlertIcon,
  Modal,
  ModalBody,
  ModalCloseButton,
  ModalContent,
  ModalHeader,
  ModalOverlay,
  ModalProps,
  Text,
} from "@chakra-ui/react";
import { invoke } from "@tauri-apps/api/core";
import { openUrl } from "@tauri-apps/plugin-opener";
import { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import OAuthLoginPanel from "@/components/oauth-login-panel";
import { useGlobalData } from "@/contexts/global-data";
import { PlayerType } from "@/enums/account";
import { DeviceAuthResponseInfo, Player } from "@/models/account";
import { AccountService } from "@/services/account";

interface Props extends Omit<ModalProps, "children"> {
  player?: Player;
  onSuccess?: () => void;
  onError?: () => void;
}
export default function MicrosoftLogin({
  player,
  onSuccess,
  onError,
  ...props
}: Props) {
  const { t } = useTranslation();
  const { getPlayerList } = useGlobalData();
  const [enabled, setEnabled] = useState<boolean>();
  const [code, setCode] = useState<DeviceAuthResponseInfo>();
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);
  const attempt = useRef(0);
  useEffect(() => {
    if (!props.isOpen) return;
    const current = ++attempt.current;
    setError("");
    setCode(undefined);
    setBusy(false);
    setEnabled(undefined);
    invoke<boolean>("microsoft_configured")
      .then((ok) => {
        if (attempt.current === current) setEnabled(ok);
      })
      .catch(() => {
        if (attempt.current === current) setEnabled(false);
      });
    return () => {
      attempt.current = current + 1;
    };
  }, [props.isOpen]);
  const close = () => {
    attempt.current++;
    if (busy || code) void AccountService.cancelOAuth();
    props.onClose();
    onError?.();
  };
  const login = async () => {
    if (!enabled || busy) return;
    const current = attempt.current;
    setBusy(true);
    setError("");
    try {
      if (!code) {
        const result = await AccountService.fetchOAuthCode(
          PlayerType.Microsoft
        );
        if (current !== attempt.current) return;
        if (result.status !== "success") {
          setError(result.details || result.message);
          return;
        }
        setCode(result.data);
        return;
      }
      const uri = new URL(code.verificationUri);
      if (
        ![
          "microsoft.com",
          "www.microsoft.com",
          "login.microsoftonline.com",
          "login.live.com",
        ].includes(uri.hostname) ||
        uri.protocol !== "https:"
      )
        throw new Error();
      await openUrl(uri.href);
      if (current !== attempt.current) return;
      const result = player
        ? await AccountService.reloginPlayerOAuth(player.id, code)
        : await AccountService.addPlayerOAuth(PlayerType.Microsoft, code);
      if (current !== attempt.current) return;
      if (result.status !== "success") {
        setError(result.details || result.message);
        setCode(undefined);
        return;
      }
      getPlayerList(true);
      props.onClose();
      onSuccess?.();
    } catch {
      if (current === attempt.current) {
        setCode(undefined);
        setError(t("MicrosoftOnly.failed"));
      }
    } finally {
      if (current === attempt.current) setBusy(false);
    }
  };
  return (
    <Modal {...props} onClose={close}>
      <ModalOverlay />
      <ModalContent>
        <ModalHeader>
          Microsoft · {player?.name || t("AccountsPage.button.addPlayer")}
        </ModalHeader>
        <ModalCloseButton />
        <ModalBody pb={5}>
          <Text mb={3}>{t("MicrosoftOnly.notice")}</Text>
          {enabled === false && (
            <Alert status="warning">
              <AlertIcon />
              {t("MicrosoftOnly.missing")}
            </Alert>
          )}
          {error && (
            <Alert status="error">
              <AlertIcon />
              {error}
            </Alert>
          )}
          {enabled && (
            <OAuthLoginPanel
              authType={PlayerType.Microsoft}
              authCode={code?.userCode}
              callback={login}
              isLoading={busy}
            />
          )}
        </ModalBody>
      </ModalContent>
    </Modal>
  );
}
