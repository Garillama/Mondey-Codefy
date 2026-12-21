import type { CalendarViewMode, TaskDto } from '../types/task';

const ISO_DATE_PATTERN = /^(\d{4})-(\d{2})-(\d{2})$/;
const TIME_PATTERN = /^([01]\d|2[0-3]):([0-5]\d)$/;

const MONTH_NAMES: readonly string[] = [
  'enero',
  'febrero',
  'marzo',
  'abril',
  'mayo',
  'junio',
  'julio',
  'agosto',
  'septiembre',
  'octubre',
  'noviembre',
  'diciembre',
];

const WEEKDAY_NAMES: readonly string[] = [
  'Lunes',
  'Martes',
  'Miércoles',
  'Jueves',
  'Viernes',
  'Sábado',
  'Domingo',
];

export const WEEKDAY_SHORT_LABELS: readonly string[] = [
  'Lun',
  'Mar',
  'Mié',
  'Jue',
  'Vie',
  'Sáb',
  'Dom',
];

export interface CalendarDay {
  date: Date;
  dateString: string;
  isCurrentMonth: boolean;
  isToday: boolean;
}

export function pad2(value: number): string {
  return String(value).padStart(2, '0');
}

export function startOfLocalDay(date: Date): Date {
  return new Date(date.getFullYear(), date.getMonth(), date.getDate());
}

export function formatLocalDate(date: Date): string {
  return `${date.getFullYear()}-${pad2(date.getMonth() + 1)}-${pad2(date.getDate())}`;
}

export function getTodayLocalDateString(now: Date = new Date()): string {
  return formatLocalDate(now);
}

function buildLocalDate(year: number, month: number, day: number): Date {
  const date = new Date(2000, 0, 1);
  date.setFullYear(year, month - 1, day);
  date.setHours(0, 0, 0, 0);
  return date;
}

function parseDateParts(value: string): { year: number; month: number; day: number } | null {
  const match = ISO_DATE_PATTERN.exec(value);
  if (!match) {
    return null;
  }

  const year = Number(match[1]);
  const month = Number(match[2]);
  const day = Number(match[3]);

  if (year < 1 || month < 1 || month > 12 || day < 1 || day > 31) {
    return null;
  }

  const candidate = buildLocalDate(year, month, day);
  if (
    candidate.getFullYear() !== year ||
    candidate.getMonth() !== month - 1 ||
    candidate.getDate() !== day
  ) {
    return null;
  }

  return { year, month, day };
}

export function isValidLocalDateString(value: string): boolean {
  return parseDateParts(value) !== null;
}

export function parseLocalDate(value: string): Date {
  const parts = parseDateParts(value);
  if (!parts) {
    throw new RangeError(`Fecha local inválida: "${value}"`);
  }
  return buildLocalDate(parts.year, parts.month, parts.day);
}

export function addDaysLocal(date: Date, amount: number): Date {
  return new Date(date.getFullYear(), date.getMonth(), date.getDate() + amount);
}

export function addMonthsLocal(date: Date, amount: number): Date {
  const targetMonthIndex = date.getMonth() + amount;
  const targetYear = date.getFullYear() + Math.floor(targetMonthIndex / 12);
  const normalizedMonthIndex = ((targetMonthIndex % 12) + 12) % 12;
  const lastDayOfTargetMonth = new Date(targetYear, normalizedMonthIndex + 1, 0).getDate();
  const targetDay = Math.min(date.getDate(), lastDayOfTargetMonth);
  return new Date(targetYear, normalizedMonthIndex, targetDay);
}

export function startOfWeek(date: Date): Date {
  const dayOfWeek = date.getDay();
  const offset = dayOfWeek === 0 ? -6 : 1 - dayOfWeek;
  return addDaysLocal(startOfLocalDay(date), offset);
}

export function endOfWeek(date: Date): Date {
  return addDaysLocal(startOfWeek(date), 6);
}

export function shiftViewDate(
  viewDate: Date,
  mode: CalendarViewMode,
  delta: number
): Date {
  switch (mode) {
    case 'month':
      return addMonthsLocal(viewDate, delta);
    case 'week':
      return addDaysLocal(viewDate, 7 * delta);
    case 'day':
      return addDaysLocal(viewDate, delta);
    case 'agenda':
      return addDaysLocal(viewDate, 7 * delta);
  }
}

function makeCalendarDay(date: Date, referenceMonth: number, todayString: string): CalendarDay {
  const dateString = formatLocalDate(date);
  return {
    date,
    dateString,
    isCurrentMonth: date.getMonth() === referenceMonth,
    isToday: dateString === todayString,
  };
}

export function buildMonthGrid(viewDate: Date, now: Date = new Date()): CalendarDay[] {
  const year = viewDate.getFullYear();
  const monthIndex = viewDate.getMonth();
  const firstDay = new Date(year, monthIndex, 1);
  const lastDay = new Date(year, monthIndex + 1, 0);
  const gridStart = startOfWeek(firstDay);
  const gridEnd = endOfWeek(lastDay);
  const todayString = getTodayLocalDateString(now);

  const cells: CalendarDay[] = [];
  let cursor = gridStart;
  while (cursor.getTime() <= gridEnd.getTime()) {
    cells.push(makeCalendarDay(cursor, monthIndex, todayString));
    cursor = addDaysLocal(cursor, 1);
  }
  return cells;
}

export function buildWeekGrid(viewDate: Date, now: Date = new Date()): CalendarDay[] {
  const start = startOfWeek(viewDate);
  const todayString = getTodayLocalDateString(now);
  const cells: CalendarDay[] = [];
  for (let index = 0; index < 7; index += 1) {
    cells.push(makeCalendarDay(addDaysLocal(start, index), viewDate.getMonth(), todayString));
  }
  return cells;
}

export function buildDayGrid(viewDate: Date, now: Date = new Date()): CalendarDay[] {
  const day = startOfLocalDay(viewDate);
  return [makeCalendarDay(day, viewDate.getMonth(), getTodayLocalDateString(now))];
}

export const HOUR_LABELS: readonly string[] = Array.from(
  { length: 24 },
  (_, hour) => `${pad2(hour)}:00`
);

function capitalize(value: string): string {
  if (value.length === 0) {
    return value;
  }
  return value.charAt(0).toUpperCase() + value.slice(1);
}

export function formatMonthTitle(viewDate: Date): string {
  return capitalize(`${MONTH_NAMES[viewDate.getMonth()]} ${viewDate.getFullYear()}`);
}

export function formatWeekTitle(viewDate: Date): string {
  const start = startOfWeek(viewDate);
  const end = endOfWeek(viewDate);
  const startDay = start.getDate();
  const endDay = end.getDate();
  const startMonth = MONTH_NAMES[start.getMonth()];
  const endMonth = MONTH_NAMES[end.getMonth()];
  const startYear = start.getFullYear();
  const endYear = end.getFullYear();

  if (startYear !== endYear) {
    return capitalize(`${startDay} ${startMonth} ${startYear} – ${endDay} ${endMonth} ${endYear}`);
  }
  if (start.getMonth() !== end.getMonth()) {
    return capitalize(`${startDay} ${startMonth} – ${endDay} ${endMonth} ${startYear}`);
  }
  return capitalize(`${startDay} – ${endDay} ${startMonth} ${startYear}`);
}

export function formatDayTitle(viewDate: Date): string {
  const dayIndex = viewDate.getDay() === 0 ? 6 : viewDate.getDay() - 1;
  const weekday = WEEKDAY_NAMES[dayIndex];
  return `${weekday} ${viewDate.getDate()} de ${MONTH_NAMES[viewDate.getMonth()]} de ${viewDate.getFullYear()}`;
}

export function isValidTimeString(value: string): boolean {
  return TIME_PATTERN.test(value);
}

export function validateTimeRange(
  startTime?: string | null,
  endTime?: string | null
): string | null {
  const start = startTime && startTime.length > 0 ? startTime : null;
  const end = endTime && endTime.length > 0 ? endTime : null;

  if (start === null && end === null) {
    return null;
  }
  if (start === null || end === null) {
    return 'Debes indicar hora de inicio y hora de fin.';
  }
  if (!isValidTimeString(start) || !isValidTimeString(end)) {
    return 'Formato de hora inválido. Usa HH:MM en formato de 24 horas.';
  }
  if (end <= start) {
    return 'La hora de fin debe ser posterior a la hora de inicio.';
  }
  return null;
}

export function isValidTimeRange(
  startTime?: string | null,
  endTime?: string | null
): boolean {
  return validateTimeRange(startTime, endTime) === null;
}

export function formatTimeRange(
  startTime: string | null | undefined,
  endTime: string | null | undefined
): string {
  if (startTime && endTime) {
    return `${startTime} – ${endTime}`;
  }
  return startTime ?? '';
}

export function isTaskOverdue(
  task: Pick<TaskDto, 'scheduledDate' | 'status'>,
  today: string = getTodayLocalDateString()
): boolean {
  if (task.scheduledDate === null) {
    return false;
  }
  if (task.status === 'done' || task.status === 'cancelled') {
    return false;
  }
  return task.scheduledDate < today;
}
