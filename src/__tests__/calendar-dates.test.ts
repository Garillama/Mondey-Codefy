import { describe, expect, it } from 'vitest';

import {
  addMonthsLocal,
  buildDayGrid,
  buildMonthGrid,
  buildWeekGrid,
  formatDayTitle,
  formatLocalDate,
  formatMonthTitle,
  formatWeekTitle,
  getTodayLocalDateString,
  isTaskOverdue,
  isValidLocalDateString,
  isValidTimeRange,
  isValidTimeString,
  parseLocalDate,
  shiftViewDate,
  validateTimeRange,
  WEEKDAY_SHORT_LABELS,
} from '../lib/calendar-dates';

describe('calendar-dates', () => {
  it('formats local dates without UTC drift', () => {
    const date = new Date(2026, 11, 23, 23, 45, 0);
    expect(formatLocalDate(date)).toBe('2026-12-23');
    expect(formatLocalDate(new Date(2026, 0, 5))).toBe('2026-01-05');
  });

  it('parses YYYY-MM-DD as local midnight', () => {
    const parsed = parseLocalDate('2026-12-23');
    expect(parsed.getFullYear()).toBe(2026);
    expect(parsed.getMonth()).toBe(11);
    expect(parsed.getDate()).toBe(23);
    expect(parsed.getHours()).toBe(0);
    expect(parsed.getMinutes()).toBe(0);
    expect(formatLocalDate(parsed)).toBe('2026-12-23');
  });

  it('rejects invalid date strings', () => {
    expect(isValidLocalDateString('2026-02-29')).toBe(false);
    expect(isValidLocalDateString('2026-13-01')).toBe(false);
    expect(isValidLocalDateString('23-12-2026')).toBe(false);
    expect(() => parseLocalDate('2026-02-30')).toThrow(RangeError);
    expect(isValidLocalDateString('2028-02-29')).toBe(true);
  });

  it('adds months clamping the day to the target month length', () => {
    expect(formatLocalDate(addMonthsLocal(new Date(2026, 0, 31), 1))).toBe('2026-02-28');
    expect(formatLocalDate(addMonthsLocal(new Date(2026, 11, 15), 1))).toBe('2027-01-15');
    expect(formatLocalDate(addMonthsLocal(new Date(2026, 0, 15), -1))).toBe('2025-12-15');
  });

  it('builds a Monday-first month grid with complete weeks', () => {
    const grid = buildMonthGrid(new Date(2026, 11, 15), new Date(2026, 11, 21));
    expect(grid.length % 7).toBe(0);
    expect(grid.length).toBe(35);
    expect(formatLocalDate(grid[0].date)).toBe('2026-11-30'); // lunes previo al 1 de dic
    expect(grid[2].isCurrentMonth).toBe(true);
    expect(formatLocalDate(grid[2].date)).toBe('2026-12-02');
    expect(grid[0].isCurrentMonth).toBe(false);

    const todayCell = grid.find((cell) => cell.dateString === '2026-12-21');
    expect(todayCell?.isToday).toBe(true);
    expect(grid.filter((cell) => cell.isToday)).toHaveLength(1);
  });

  it('builds a 42-cell month grid when the month spans six weeks', () => {
    const grid = buildMonthGrid(new Date(2026, 7, 1), new Date(2026, 7, 10));
    expect(grid.length).toBe(42);
    expect(grid[0].date.getDay()).toBe(1);
    expect(grid[grid.length - 1].date.getDay()).toBe(0);
  });

  it('builds a 7-day week grid from Monday to Sunday', () => {
    const week = buildWeekGrid(new Date(2026, 11, 24), new Date(2026, 11, 21));
    expect(week).toHaveLength(7);
    expect(week[0].dateString).toBe('2026-12-21');
    expect(week[6].dateString).toBe('2026-12-27');
    expect(week[0].isToday).toBe(true);
    expect(week[0].date.getDay()).toBe(1);
    expect(WEEKDAY_SHORT_LABELS).toHaveLength(7);
  });

  it('builds a single-day grid', () => {
    const day = buildDayGrid(new Date(2026, 11, 21, 18, 30), new Date(2026, 11, 21));
    expect(day).toHaveLength(1);
    expect(day[0].dateString).toBe('2026-12-21');
    expect(day[0].isToday).toBe(true);
    expect(day[0].isCurrentMonth).toBe(true);
  });

  it('shifts view dates per calendar mode', () => {
    const base = new Date(2026, 11, 21);
    expect(formatLocalDate(shiftViewDate(base, 'month', 1))).toBe('2027-01-21');
    expect(formatLocalDate(shiftViewDate(base, 'week', -1))).toBe('2026-12-14');
    expect(formatLocalDate(shiftViewDate(base, 'day', 1))).toBe('2026-12-22');
    expect(formatLocalDate(shiftViewDate(base, 'agenda', 1))).toBe('2026-12-28');
  });

  it('formats Spanish titles', () => {
    const date = new Date(2026, 11, 21);
    expect(formatMonthTitle(date)).toBe('Diciembre 2026');
    expect(formatWeekTitle(date)).toBe('21 – 27 diciembre 2026');
    expect(formatDayTitle(date)).toBe('Lunes 21 de diciembre de 2026');
    expect(getTodayLocalDateString(date)).toBe('2026-12-21');
  });

  it('validates time strings and ranges', () => {
    expect(isValidTimeString('00:00')).toBe(true);
    expect(isValidTimeString('23:59')).toBe(true);
    expect(isValidTimeString('24:00')).toBe(false);
    expect(isValidTimeString('9:00')).toBe(false);

    expect(isValidTimeRange(null, null)).toBe(true);
    expect(isValidTimeRange('09:00', '10:30')).toBe(true);
    expect(isValidTimeRange('09:00', '09:00')).toBe(false);
    expect(isValidTimeRange('10:00', '09:00')).toBe(false);
    expect(isValidTimeRange('09:00', null)).toBe(false);
    expect(validateTimeRange(null, null)).toBeNull();
    expect(validateTimeRange('09:00', null)).toBe('Debes indicar hora de inicio y hora de fin.');
    expect(validateTimeRange('09:00', '10:00')).toBeNull();
  });

  it('detects overdue tasks excluding done and cancelled', () => {
    const today = '2026-12-21';
    expect(isTaskOverdue({ scheduledDate: '2026-12-20', status: 'todo' }, today)).toBe(true);
    expect(isTaskOverdue({ scheduledDate: '2026-12-21', status: 'todo' }, today)).toBe(false);
    expect(isTaskOverdue({ scheduledDate: null, status: 'todo' }, today)).toBe(false);
    expect(isTaskOverdue({ scheduledDate: '2026-12-20', status: 'done' }, today)).toBe(false);
    expect(isTaskOverdue({ scheduledDate: '2026-12-20', status: 'cancelled' }, today)).toBe(false);
    expect(isTaskOverdue({ scheduledDate: '2026-12-20', status: 'blocked' }, today)).toBe(true);
  });
});
