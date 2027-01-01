<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Action\BoundAction;
use Halogen\Notification;
use Halogen\Schema\Outcome;
use Halogen\Schema\Status;

/**
 * What a bulk action's run did with each record, and the toast that sums it up.
 *
 * @internal
 *
 * @phpstan-type Outcomes array{succeeded: list<array{key: string, title: string|null}>, left: list<array{key: string, outcome: string, reason: string|null, title: string|null}>}
 */
final class BulkOutcome
{
    private const int NAMED_RECORDS = 3;

    private const int GIVEN_REASONS = 3;

    /** @var list<array{key: string, title: string|null}> */
    private array $succeeded = [];

    /** @var list<array{key: string, outcome: Outcome, reason: string|null, title: string|null}> */
    private array $left = [];

    public function __construct(private readonly string $label, private readonly ?string $successTitle = null, private readonly ?string $failureTitle = null, private readonly bool $isDelete = false) {}

    public static function of(BoundAction $action): self
    {
        $own = $action->own();

        return new self($action->label(), $own?->successNotificationTitle, $own?->failureNotificationTitle, $action->isBuiltin('delete'));
    }

    /** @return Outcomes As a cache keeps them. */
    public function toArray(): array
    {
        return ['succeeded' => $this->succeeded, 'left' => array_map(fn (array $one): array => [...$one, 'outcome' => $one['outcome']->value], $this->left)];
    }

    /** @param Outcomes $outcomes */
    public function add(array $outcomes): void
    {
        array_push($this->succeeded, ...$outcomes['succeeded']);
        array_push($this->left, ...array_map(fn (array $one): array => [...$one, 'outcome' => Outcome::from($one['outcome'])], $outcomes['left']));
    }

    public function succeed(string $key, ?string $title): void
    {
        $this->succeeded[] = ['key' => $key, 'title' => $title];
    }

    /** @param Outcome::Rejected|Outcome::Failed|Outcome::NotAttempted $outcome */
    public function leave(Outcome $outcome, string $key, ?string $title = null, ?string $reason = null): void
    {
        $this->left[] = ['key' => $key, 'outcome' => $outcome, 'reason' => $reason === null || $reason === '' ? null : rtrim($reason, '.'), 'title' => $title];
    }

    public function succeeded(): int
    {
        return count($this->succeeded);
    }

    public function leftAny(): bool
    {
        return $this->left !== [];
    }

    public function hasFailed(): bool
    {
        return $this->failure() !== null;
    }

    /**
     * Counts the records that a failure rolled back, and those that the run never reached, as not attempted for its reason, in the
     * order of the selection.
     *
     * @param  list<string>  $keys
     */
    public function undo(array $keys): void
    {
        $reason = $this->failure()['reason'] ?? null;
        $titles = array_column($this->succeeded, 'title', 'key');
        $this->succeeded = [];
        foreach (array_diff($keys, array_column($this->left, 'key')) as $key) {
            $this->leave(Outcome::NotAttempted, $key, $titles[$key] ?? null, $reason);
        }
        $places = array_flip($keys);
        usort($this->left, fn (array $one, array $other): int => $places[$one['key']] <=> $places[$other['key']]);
    }

    public function toast(): Notification
    {
        $skipped = count($this->left);
        $toast = Notification::make($this->title($skipped))->status(match (true) {
            $skipped === 0 => Status::Success,
            $this->succeeded === [] => Status::Danger,
            default => Status::Warning,
        });

        return $skipped === 0 ? $toast : $toast->body(implode(' ', array_map($this->sentence(...), $this->groups())));
    }

    private function title(int $skipped): string
    {
        $written = $skipped === 0 ? $this->successTitle : $this->failureTitle;
        $key = $this->isDelete ? 'bulk_actions.deleted' : 'bulk_actions.ran';
        $done = count($this->succeeded);

        return $written ?? Catalog::current()->message($skipped === 0 ? $key : "{$key}_and_skipped", [
            'label' => $this->label,
            'count' => $done,
            'deleted' => $done,
            'skipped' => $skipped,
        ]);
    }

    /** @return array{key: string, outcome: Outcome, reason: string|null, title: string|null}|null */
    private function failure(): ?array
    {
        return array_find($this->left, fn (array $one): bool => $one['outcome'] === Outcome::Failed);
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
        $key = match ($group['outcome']) {
            Outcome::Failed => 'bulk_actions.failed',
            Outcome::NotAttempted => 'bulk_actions.not_attempted',
            default => 'bulk_actions.skipped',
        };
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
