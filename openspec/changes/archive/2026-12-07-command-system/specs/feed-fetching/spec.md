# Spec Delta

## MODIFIED Requirements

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
