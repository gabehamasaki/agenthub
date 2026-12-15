import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { callCommand } from "../../../lib/tauri";
import type { Meeting, MeetingMessage } from "../types/meeting";

export const meetingsKey = (projectId: string) => ["meetings", projectId];
export const meetingMessagesKey = (meetingId: string) => ["meetingMessages", meetingId];

export function useMeetings(projectId: string) {
  return useQuery({
    queryKey: meetingsKey(projectId),
    queryFn: () => callCommand<Meeting[]>("list_meetings", { projectId }),
  });
}

export function useMeetingMessages(meetingId: string) {
  return useQuery({
    queryKey: meetingMessagesKey(meetingId),
    queryFn: () => callCommand<MeetingMessage[]>("list_meeting_messages", { meetingId }),
  });
}

export function useOpenMeeting(projectId: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (meeting: { topic: string; participantIds: string[] }) =>
      callCommand<Meeting>("open_meeting", { projectId, ...meeting }),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: meetingsKey(projectId) }),
  });
}

/** One command of the meeting, then everything that it may have changed is read again. */
function useMeetingAction(projectId: string, meetingId: string, command: string) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (args: Record<string, unknown> = {}) => callCommand<null>(command, { meetingId, ...args }),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: meetingsKey(projectId) });
      await queryClient.invalidateQueries({ queryKey: meetingMessagesKey(meetingId) });
    },
  });
}

export const useSayInMeeting = (projectId: string, meetingId: string) =>
  useMeetingAction(projectId, meetingId, "say_in_meeting");
export const useRequestMinutes = (projectId: string, meetingId: string) =>
  useMeetingAction(projectId, meetingId, "request_meeting_minutes");
export const useApproveMinutes = (projectId: string, meetingId: string) =>
  useMeetingAction(projectId, meetingId, "approve_meeting_minutes");
export const useCloseMeeting = (projectId: string, meetingId: string) =>
  useMeetingAction(projectId, meetingId, "close_meeting");
