# feed-fetching Specification

## Purpose

Keeps subscribed feeds up to date in the background: when feeds are fetched, how requests are made politely, how articles are stored without duplicates, and how failures are handled.

## Requirements

### Requirement: Fetch schedule
The system SHALL fetch every subscribed feed on startup if it is due, and afterwards whenever at least the configured fetch interval (`fetch.interval_minutes`, default 30 minutes) has passed since that feed's last fetch attempt, judged by wall-clock time. Due feeds SHALL be checked at least once per minute while the application runs.

#### Scenario: Startup fetch
- **WHEN** the application starts and a feed was last fetched longer ago than the fetch interval (or never)
- **THEN** that feed is fetched right away

#### Scenario: Recently fetched feed on restart
- **WHEN** the application restarts and a feed was fetched less than the fetch interval ago
- **THEN** that feed is not fetched until the interval has passed since its last fetch

#### Scenario: Configured interval
- **WHEN** the config sets `fetch.interval_minutes = 60`
- **THEN** a feed fetched 45 minutes ago is not due, and a feed fetched 61 minutes ago is

#### Scenario: Resume from sleep
- **WHEN** the computer resumes from sleep and feeds became due during sleep
- **THEN** those feeds are fetched within about one minute of resuming

#### Scenario: Manual fetch
- **WHEN** the user runs `feeds.fetch-all`
- **THEN** all feeds not already being fetched are fetched regardless of their last fetch time

### Requirement: Bounded concurrency
The system SHALL fetch at most the configured number of feeds at the same time (`fetch.max_concurrent`, default 4) and SHALL NOT start a fetch for a feed that is already being fetched.

#### Scenario: Many due feeds
- **WHEN** 10 feeds are due at once with the default configuration
- **THEN** no more than 4 requests are in flight at any moment

#### Scenario: Configured concurrency
- **WHEN** the config sets `fetch.max_concurrent = 2` and 10 feeds are due
- **THEN** no more than 2 requests are in flight at any moment

### Requirement: Conditional requests
The system SHALL send the validators (ETag, Last-Modified) received in the previous response with each fetch, and SHALL treat a "not modified" response as a successful fetch with no new articles.

#### Scenario: Unchanged feed
- **WHEN** the server answers that the feed has not changed
- **THEN** no articles are added, the feed's last fetch time is updated and any previous error is cleared

### Requirement: Article storage without duplicates
Fetched entries SHALL be stored as articles of their feed. An entry SHALL be identified by its feed-provided id, or by its link if there is no id, or by its title and date if there is neither. Entries already stored SHALL NOT be duplicated and SHALL keep their read state.

#### Scenario: New entries
- **WHEN** a fetch returns entries not seen before
- **THEN** they are stored as unread articles and appear in the article list

#### Scenario: Repeated entries
- **WHEN** a fetch returns entries that are already stored
- **THEN** no duplicate articles are created and their read state is unchanged

#### Scenario: Missing publish date
- **WHEN** an entry has no published or updated date
- **THEN** it is stored and ordered by the time it was fetched

### Requirement: Per-feed failure isolation
A failing feed SHALL NOT prevent other feeds from being fetched. Failures SHALL be recorded on the feed (last error and count of consecutive failures), and the failing feed SHALL be retried at its normal interval. A later successful fetch SHALL clear the error.

#### Scenario: One feed down
- **WHEN** one feed returns a server error and others succeed
- **THEN** the other feeds' articles are stored
- **AND** the failing feed records the error and is retried 30 minutes later

#### Scenario: Recovery
- **WHEN** a previously failing feed is fetched successfully
- **THEN** its recorded error is cleared and its failure count resets to zero

#### Scenario: Oversized or invalid response
- **WHEN** a feed response is larger than 10 MB or cannot be parsed as a feed
- **THEN** the fetch is recorded as failed and no articles are changed

### Requirement: Network environment
Fetching SHALL honor the operating system's trusted certificates and proxy settings, and SHALL time out on unresponsive servers.

#### Scenario: Corporate TLS inspection
- **WHEN** the network uses a TLS-inspecting proxy whose root certificate is trusted by the operating system
- **THEN** feeds are fetched without certificate errors

#### Scenario: Unresponsive server
- **WHEN** a server accepts the connection but never responds
- **THEN** the fetch fails with a timeout after at most about 30 seconds and is recorded as failed
