<?php

declare(strict_types=1);

namespace Halogen\EmailTexts;

use Illuminate\Contracts\Cache\Repository;
use Illuminate\Database\Query\Builder;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\DB;
use stdClass;

/**
 * The texts of the table, which a send reads from the cache.
 *
 * @internal
 */
final class StoredTexts
{
    /** The scope of the application's own texts. A tenant's is its key. */
    public const string APPLICATION = '';

    private const int SECONDS = 3600;

    /**
     * The scope's texts of the email. The cache keeps those of every email together: they are few, and a page counts those of
     * each.
     *
     * @return list<StoredText>
     */
    public function of(string $scope, string $email): array
    {
        /** @var list<array<string, mixed>>|null $rows */
        $rows = self::cache()->get(self::key($scope));
        if ($rows === null) {
            $rows = self::rows($this->scope($scope));
            // `add()` keeps what a save put after this read began, where `put()` would bring the old texts back.
            self::cache()->add(self::key($scope), $rows, self::SECONDS);
        }

        return array_values(array_filter(array_map(self::text(...), $rows), fn (StoredText $text): bool => $text->email === $email));
    }

    /** The text as the table has it, whatever the cache keeps. */
    public function find(string $scope, string $email, string $locale): ?StoredText
    {
        $row = self::rows($this->row($scope, $email, $locale))[0] ?? null;

        return $row === null ? null : self::text($row);
    }

    /** Writes over the text of the revision, which is 0 where there is none yet. False where another save came first. */
    public function save(string $scope, string $email, string $locale, Wording $wording, int $revision): bool
    {
        $values = ['subject' => $wording->subject, 'body' => $wording->body, 'revision' => $revision + 1, 'updated_at' => now()];
        $written = $revision === 0
            ? DB::table('halogen_email_texts')->insertOrIgnore([...$values, 'tenant' => $scope, 'email' => $email, 'locale' => $locale, 'created_at' => now()])
            : $this->row($scope, $email, $locale)->where('revision', $revision)->update($values);
        if ($written === 0) {
            return false;
        }
        $this->refresh($scope);

        return true;
    }

    public function reset(string $scope, string $email, string $locale): void
    {
        $this->row($scope, $email, $locale)->delete();
        $this->refresh($scope);
    }

    private function refresh(string $scope): void
    {
        // The save has committed by then, so a cache that refuses the texts is reported rather than failing it.
        DB::afterCommit(fn () => rescue(fn () => self::cache()->put(self::key($scope), self::rows($this->scope($scope)), self::SECONDS)));
    }

    private function scope(string $scope): Builder
    {
        return DB::table('halogen_email_texts')->where('tenant', $scope);
    }

    private function row(string $scope, string $email, string $locale): Builder
    {
        return $this->scope($scope)->where('email', $email)->where('locale', $locale);
    }

    /** @return list<array<string, mixed>> */
    private static function rows(Builder $query): array
    {
        return array_values($query->orderBy('id')->get(['email', 'locale', 'subject', 'body', 'revision', 'updated_at'])
            ->map(fn (stdClass $row): array => (array) $row)->all());
    }

    /** @param array<string, mixed> $row */
    private static function text(array $row): StoredText
    {
        $text = fn (string $column): string => is_scalar($row[$column]) ? (string) $row[$column] : '';

        return new StoredText($text('email'), $text('locale'), new Wording($text('subject'), $text('body')), (int) $text('revision'), $row['updated_at'] === null ? null : $text('updated_at'));
    }

    private static function cache(): Repository
    {
        return Cache::memo();
    }

    private static function key(string $scope): string
    {
        return "halogen-email-texts:{$scope}";
    }
}
