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

    /** @return list<string> */
    private function caller(string $for): array
    {
        $tenant = $this->tenant->get();
        $user = $this->program->user->getAuthIdentifier();

        return [$for, $this->panel->id, $tenant === null ? '' : (string) json_encode($tenant->getKey()), $this->program->user->getMorphClass(), (string) json_encode($user), $this->program->credential];
    }
}
