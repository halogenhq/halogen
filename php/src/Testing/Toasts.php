<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Halogen\Notification;
use Halogen\Schema\Status;
use PHPUnit\Framework\Assert;

/** @internal */
final class Toasts
{
    /** @param array<mixed> $flash */
    public static function assertHas(array $flash, Status $status, ?string $title, string $cause = ''): void
    {
        $toasts = self::of($flash);
        $found = array_any($toasts, fn (array $toast): bool => $toast[0] === $status->value && ($title === null || $toast[1] === $title));
        Assert::assertTrue($found, "No toast [{$status->value}".($title === null ? '' : ": {$title}").'] among '.json_encode($toasts, JSON_UNESCAPED_UNICODE).'.'.$cause);
    }

    /** @param array<mixed> $flash */
    public static function assertHolds(array $flash, Notification $notification, string $cause = ''): void
    {
        $toasts = is_array($flash['toasts'] ?? null) ? $flash['toasts'] : [];
        $isShown = in_array($notification->toArray(), $toasts);
        Assert::assertTrue($isShown, 'No toast '.json_encode($notification->toArray(), JSON_UNESCAPED_UNICODE).' among '.json_encode(array_values($toasts), JSON_UNESCAPED_UNICODE).'.'.$cause);
    }

    /** @param array<mixed> $flash */
    public static function assertNone(array $flash): void
    {
        Assert::assertSame([], self::of($flash), 'The user is notified.');
    }

    /**
     * @param  array<mixed>  $flash
     * @return list<array{mixed, mixed}>
     */
    private static function of(array $flash): array
    {
        $toasts = is_array($flash['toasts'] ?? null) ? $flash['toasts'] : [];

        return array_map(fn (mixed $toast): array => is_array($toast) ? [$toast['status'] ?? null, $toast['title'] ?? null] : [null, null], array_values($toasts));
    }
}
