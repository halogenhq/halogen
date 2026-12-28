<?php

declare(strict_types=1);

namespace Halogen\Ai\Tools;

use Halogen\Ai\Program;
use Halogen\PanelDefinition;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Contracts\Encryption\DecryptException;
use Illuminate\Support\Facades\Crypt;
use Illuminate\Support\Facades\Date;

/**
 * What a client carries from one call to a later one, which it can't read, change or hand to another caller.
 *
 * @internal
 */
final readonly class Seals
{
    private const int CURSOR_SECONDS = 3600;

    public function __construct(private PanelDefinition $panel, private CurrentTenant $tenant, private Program $program) {}

    /**
     * @param  string  $for  What the seal is of, such as `cursor`.
     * @param  array<string, mixed>  $value
     */
    public function seal(string $for, array $value, int $seconds): string
    {
        return Crypt::encryptString(json_encode(['by' => $this->caller($for), 'until' => Date::now()->getTimestamp() + $seconds, 'value' => $value], JSON_THROW_ON_ERROR));
    }

    /** @return array<string, mixed>|null Null for one that expired, that another caller got, or that the server didn't write. */
    public function open(string $for, string $sealed): ?array
    {
        try {
            $held = json_decode(Crypt::decryptString($sealed), true);
        } catch (DecryptException) {
            return null;
        }
        $isOwn = is_array($held) && ($held['by'] ?? null) === $this->caller($for) && ($held['until'] ?? 0) > Date::now()->getTimestamp();

        /** @var array<string, mixed>|null */
        return $isOwn && is_array($held['value'] ?? null) ? $held['value'] : null;
    }

    /**
     * What reads the page of a list after this one, which carries the rest of the query. Null on the last.
     *
     * @param  array<string, mixed>  $query  As `ListQuery::ofProgram()` takes it.
     * @param  array<string, mixed>  $pagination
     */
    public function cursor(string $list, array $query, array $pagination): ?string
    {
        $next = match (true) {
            isset($pagination['next_cursor']) => ['cursor' => $pagination['next_cursor']],
            isset($pagination['next_page_url']) => ['page' => (is_int($pagination['current_page'] ?? null) ? $pagination['current_page'] : 1) + 1],
            default => null,
        };

        return $next === null ? null : $this->seal('cursor', ['list' => $list, 'query' => [...array_diff_key($query, ['page' => true, 'cursor' => true]), ...$next]], self::CURSOR_SECONDS);
    }

    /** @return array<string, mixed>|null Null for a cursor that expired, or that came from another list. */
    public function queryOf(string $list, string $cursor): ?array
    {
        $held = $this->open('cursor', $cursor);

        /** @var array<string, mixed>|null */
        return $held !== null && $held['list'] === $list && is_array($held['query']) ? $held['query'] : null;
    }

    /** @return list<string> */
    private function caller(string $for): array
    {
        $tenant = $this->tenant->get();
        $user = $this->program->user->getAuthIdentifier();

        return [$for, $this->panel->id, $tenant === null ? '' : (string) json_encode($tenant->getKey()), $this->program->user->getMorphClass(), (string) json_encode($user), $this->program->credential];
    }
}
