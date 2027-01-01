<?php

declare(strict_types=1);

namespace Halogen\Redirects;

use Illuminate\Contracts\Database\Query\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\DB;

/**
 * What the plugin hears of the models that `Redirects::owner()` names.
 *
 * @internal
 */
final class Renames
{
    public static function keep(Model&HasLink $record): void
    {
        $column = $record->linkColumn();
        if (! $record->wasChanged($column)) {
            return;
        }
        $old = $record->link(self::text($record->getPrevious()[$column] ?? null));
        $link = $record->link(self::text($record->getChanges()[$column] ?? null));
        if ($old === null || $link === null) {
            return;
        }
        [$from, $to] = [Address::pathOf($old), Address::pathOf($link)];
        if ($from !== $to && Address::fits($from)) {
            DB::transaction(fn () => self::lead($record, $from, $to, $link));
        }
    }

    /** A deleted record's old addresses lead to a page that the website lost. One in the trash may come back. */
    public static function forget(Model&HasLink $record): void
    {
        if (! method_exists($record, 'isForceDeleting') || $record->isForceDeleting() === true) {
            Redirect::ofRecord($record)->delete();
        }
    }

    /**
     * The addresses that led to the old one lead straight to the record too, and its page leads nowhere else. A redirect of the
     * old address that somebody added stays as they set it.
     */
    private static function lead(Model $record, string $from, string $to, string $link): void
    {
        Redirect::query()->where('from_path', $to)
            ->where(fn (Builder $redirects) => $redirects->whereNotNull('owner_type')->orWhere('to_path', $from))
            ->delete();
        Redirect::query()->where('to_path', $from)->update(['to_path' => $link]);
        $kept = Redirect::query()->where('from_path', $from)->first() ?? new Redirect(['from_path' => $from]);
        if ($kept->exists && $kept->owner_type === null) {
            return;
        }
        $kept->forceFill(['owner_type' => $record->getMorphClass(), 'owner_id' => self::text($record->getKey()), 'to_path' => $link, 'status' => RedirectStatus::Permanent])->save();
        MissingPage::forget($from);
    }

    private static function text(mixed $value): string
    {
        return is_scalar($value) ? (string) $value : '';
    }
}
