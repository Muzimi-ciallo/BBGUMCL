import {
  Box,
  Button,
  HStack,
  Icon,
  Text,
  VStack,
  useDisclosure,
} from "@chakra-ui/react";
import router from "next/router";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { LuLayoutGrid, LuLayoutList, LuPlus } from "react-icons/lu";
import SegmentedControl from "@/components/common/segmented";
import AddPlayerModal from "@/components/modals/add-player-modal";
import PlayersView from "@/components/players-view";
import { useLauncherConfig } from "@/contexts/config";
import { useGlobalData } from "@/contexts/global-data";
import { Player } from "@/models/account";

const AccountsPage = () => {
  const { t } = useTranslation();
  const { config, update } = useLauncherConfig();
  const primaryColor = config.appearance.theme.primaryColor;
  const selectedViewType = config.states.accountsPage.viewType;
  const { getPlayerList, selectedPlayer } = useGlobalData();
  const [playerList, setPlayerList] = useState<Player[]>([]);
  const {
    isOpen: isAddPlayerModalOpen,
    onOpen: onAddPlayerModalOpen,
    onClose: onAddPlayerModalClose,
  } = useDisclosure();

  useEffect(() => {
    setPlayerList(getPlayerList() || []);
  }, [getPlayerList]);

  useEffect(() => {
    const { add } = router.query;
    if (add) {
      onAddPlayerModalOpen();
      router.replace("/accounts", undefined, { shallow: true });
    }
  }, [onAddPlayerModalOpen]);
  const viewTypeList = [
    {
      key: "grid",
      icon: LuLayoutGrid,
      tooltip: t("AccountsPage.viewTypeList.grid"),
    },
    {
      key: "list",
      icon: LuLayoutList,
      tooltip: t("AccountsPage.viewTypeList.list"),
    },
  ];

  return (
    <VStack align="stretch" h="100%" spacing={4}>
      <HStack>
        <Box flex="1">
          <Text fontWeight="semibold">Microsoft · Minecraft Java Edition</Text>
          <Text fontSize="sm" opacity={0.8}>
            {t("MicrosoftOnly.notice")}
          </Text>
        </Box>
        <SegmentedControl
          selected={selectedViewType}
          onSelectItem={(s) => {
            update("states.accountsPage.viewType", s as string);
          }}
          size="2xs"
          ml={1}
          items={viewTypeList.map((item) => ({
            ...item,
            value: item.key,
            label: <Icon as={item.icon} />,
          }))}
          withTooltip
        />
        <Button
          leftIcon={<LuPlus />}
          size="xs"
          colorScheme={primaryColor}
          onClick={onAddPlayerModalOpen}
        >
          {t("AccountsPage.button.addPlayer")}
        </Button>
      </HStack>
      <Box overflow="auto" flexGrow={1} rounded="md">
        <PlayersView
          selectedPlayer={selectedPlayer}
          players={playerList}
          viewType={selectedViewType}
        />
      </Box>

      <AddPlayerModal
        isOpen={isAddPlayerModalOpen}
        onClose={onAddPlayerModalClose}
      />
    </VStack>
  );
};
export default AccountsPage;
