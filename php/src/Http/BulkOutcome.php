<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Notification;
use Halogen\Schema\Outcome;
use Halogen\Schema\Status;

/**
 * What a bulk action's run did with each record, and the toast that sums it up.
 *
 * @internal
 */
final class BulkOutcome
{
    private const int NAMED_RECORDS = 3;

    private const int GIVEN_REASONS = 3;

    private int $succeeded = 0;

    /** @var list<array{outcome: Outcome, reason: string|null, title: string|null}> */
    private array $left = [];

    public function succeed(): void
    {
        $this->succeeded++;
    }

    /** @param Outcome::Rejected|Outcome::Failed $outcome */
    public function leave(Outcome $outcome, ?string $title = null, ?string $reason = null): void
    {
        $this->left[] = ['outcome' => $outcome, 'reason' => $reason === null || $reason === '' ? null : rtrim($reason, '.'), 'title' => $title];
    }

    public function toast(): Notification
    {
        $catalog = Catalog::current();
        $skipped = count($this->left);
        $toast = Notification::make($catalog->message($skipped === 0 ? 'bulk_actions.deleted' : 'bulk_actions.deleted_and_skipped', ['deleted' => $this->succeeded, 'skipped' => $skipped]))
            ->status(match (true) {
                $skipped === 0 => Status::Success,
                $this->succeeded === 0 => Status::Danger,
                default => Status::Warning,
            });

        return $skipped === 0 ? $toast : $toast->body(implode(' ', array_map($this->sentence(...), $this->groups())));
    }

    /**
     * The records that one outcome and one reason hold, with the reasons past the first few left out.
     *
     * @return list<array{outcome: Outcome, reason: string|null, titles: list<string|null>}>
     */
    private function groups(): array
    {
        $given = array_slice(array_unique(array_filter(array_column($this->left, 'reason'), is_string(...))), 0, self::GIVEN_REASONS);
        $groups = [];
        foreach ($this->left as ['outcome' => $outcome, 'reason' => $reason, 'title' => $title]) {
            $reason = in_array($reason, $given, true) ? $reason : null;
            $key = "{$outcome->value}:{$reason}";
            $groups[$key] ??= ['outcome' => $outcome, 'reason' => $reason, 'titles' => []];
            $groups[$key]['titles'][] = $title;
        }

        return array_values($groups);
    }

    /** @param array{outcome: Outcome, reason: string|null, titles: list<string|null>} $group */
    private function sentence(array $group): string
    {
        $key = $group['outcome'] === Outcome::Failed ? 'bulk_actions.failed' : 'bulk_actions.skipped';
        $records = $this->named($group['titles']);

        return $group['reason'] === null
            ? Catalog::current()->message($key, ['records' => $records])
            : Catalog::current()->message("{$key}_because", ['records' => $records, 'reason' => $group['reason']]);
    }

    /** @param list<string|null> $titles */
    private function named(array $titles): string
    {
        if (in_array(null, $titles, true)) {
            return (string) count($titles);
        }
        $named = implode(', ', array_slice($titles, 0, self::NAMED_RECORDS));
        $more = count($titles) - self::NAMED_RECORDS;

        return $more > 0 ? Catalog::current()->message('bulk_actions.records_and_more', ['records' => $named, 'more' => $more]) : $named;
    }
}
