import { useQueryClient } from "@tanstack/react-query";
import { useCallback } from "react";
import { useStatusBook } from "@/api/statuses";
import { openBlockers, taskDetail } from "@/api/tasks";
import { useToast } from "@/components/ui";

/** Returns a function that warns when a task was finished while tasks that block it are still open. */
export function useBlockerWarning() {
  const client = useQueryClient();
  const toast = useToast();
  const { isDone } = useStatusBook();
  return useCallback(async (taskId: string) => {
    const detail = await client.fetchQuery({ ...taskDetail(taskId), staleTime: 0 }).catch(() => null);
    const blockers = detail ? openBlockers(detail, isDone) : [];
    if (blockers.length === 0) return;
    toast({
      title: `Finished with ${blockers.length} open ${blockers.length === 1 ? "blocker" : "blockers"}`,
      text: blockers.map(({ title }) => title).join(", "),
    });
  }, [client, toast, isDone]);
}
