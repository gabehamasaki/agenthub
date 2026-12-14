import { type QueryKey, useQueryClient } from "@tanstack/react-query";
import { listen } from "@tauri-apps/api/event";
import { useEffect } from "react";

/** Keeps cached lists up to date: each event carries a whole item to insert or replace. */
export function useListEvents<T extends { id: string }>(
  event: string,
  queryKeyOf: (item: T) => QueryKey,
) {
  const queryClient = useQueryClient();

  useEffect(() => {
    const listening = listen<T>(event, ({ payload: item }) => {
      const queryKey = queryKeyOf(item);
      queryClient.setQueryData<T[]>(queryKey, (items) => items && upsert(items, item));
      // A response already on its way may be older than this event.
      if (queryClient.isFetching({ queryKey }) > 0) {
        void queryClient.invalidateQueries({ queryKey });
      }
    });
    return () => {
      void listening.then((stopListening) => stopListening());
    };
  }, [event, queryKeyOf, queryClient]);
}

function upsert<T extends { id: string }>(items: T[], item: T): T[] {
  const index = items.findIndex(({ id }) => id === item.id);
  return index === -1 ? [...items, item] : items.with(index, item);
}
