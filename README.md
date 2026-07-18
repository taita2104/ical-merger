# ical-merger

## Introduction

The purpose of `ical-merger` is to take a list of calendar urls (in the `ical`-format) and return a single, merged calendar, accessible via the HTTP endpoint.

In the future, it should be able to be configurable, to e.g. hide the details of the events.

## Usage

To use it, there is a pre-built Docker image at `ghcr.io/dattito/ical-merger`.

It is configurable via these environment variables:

- `URLS`: A comma seperated list of the urls where the `ìcal`-calendars can be found (**REQUIRED**). Each url may carry a `|visibility` suffix that decides how much of that calendar gets published, see below
- `PORT`: The port on which the server is listening (default: `3000`)
- `HOST`: The host on which the server is listening (default: `0.0.0.0`)
- `HIDE_DETAILS`: The visibility used for the urls that carry no `|visibility` suffix: `true` means `blocker`, `false` means `full` (default: `true`)
- `TZ_OFFSETS`: A comma seperated list of timezone offsets for the calendars. A list of integers, representing the hours. If the length is smaller then the lengh of the `URLS`, then the last value of the array ist used for the `URLS` at the end of the list (default: \[0\])
- `FUTURE_DAYS_LIMIT`: Only publish events that start within this many days from today (default: no limit)

### Visibility

Every url in `URLS` can choose how much of its calendar is exposed:

- `full`: the events are published unchanged, with their real summary, description, location and attendees
- `generic` (or `generic:<label>`): every event keeps its own start and end, but all its details are replaced by a fixed label (default: `Busy`). Only the properties that say *when* an event happens survive
- `blocker` (or `blocker:<label>`): overlapping events of that calendar are collapsed into opaque busy blocks with a fixed label (default: `Blocked`)

```sh
URLS='https://work.example.com/a.ics|blocker,https://team.example.com/b.ics|generic:Work,https://public.example.com/c.ics|full'
```

A url without a suffix falls back to `HIDE_DETAILS`. Note that a calendar's events are only ever merged with the events of that same calendar, so two `blocker` calendars overlapping each other still produce two blocks.

### Excluding events

A url may also carry an `exclude:` option that drops the events whose summary contains any of the given words:

```sh
URLS='https://work.example.com/a.ics|blocker|exclude:NO;FERIE'
```

The words are separated by `;` (not `,`, which already separates the urls). The match is **case-sensitive** and on **whole words**, so `exclude:NO` drops `NO RICKY` and `RICKY NO` but keeps `biandronNO` and `no meeting`. The filtering happens before the visibility transformation, so it works together with `blocker` and `generic` too.

The visibility and `exclude:` options can appear in any order after the url, e.g. `...|exclude:NO|generic:Work`.
