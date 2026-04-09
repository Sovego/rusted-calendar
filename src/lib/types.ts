export interface Calendar {
  id: string;
  account_id: string | null;
  name: string;
  color: string;
  ctag: string | null;
  is_local_only: boolean;
}

export interface CalendarEvent {
  id: string;
  calendar_id: string;
  uid: string | null;
  etag: string | null;
  summary: string;
  description: string;
  location: string;
  dtstart: string;
  dtend: string;
  all_day: boolean;
  rrule: string | null;
  recurrence_id: string | null;
  reminders: string;
  raw_ical: string | null;
}

export interface Task {
  id: string;
  calendar_id: string;
  uid: string | null;
  etag: string | null;
  summary: string;
  description: string;
  priority: number;
  status: "needs-action" | "in-process" | "completed";
  due: string | null;
  completed_at: string | null;
  tags: string;
  parent_id: string | null;
  rrule: string | null;
  raw_ical: string | null;
}
