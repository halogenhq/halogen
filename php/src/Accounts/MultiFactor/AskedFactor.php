<?php

declare(strict_types=1);

namespace Halogen\Accounts\MultiFactor;

use Halogen\Schema\MultiFactorChallengeProvider;

/**
 * What a page that asks for a second factor shows.
 *
 * @internal
 */
final readonly class AskedFactor
{
    /**
     * @param  string|null  $id  The one that the page asks for, or null when the user has none.
     * @param  list<MultiFactorChallengeProvider>  $offered
     * @param  bool  $isCodeSent  Whether the page offers another code.
     * @param  array<string, mixed>|null  $passkeyOptions
     */
    public function __construct(public ?string $id, public array $offered, public bool $isCodeSent = false, public ?array $passkeyOptions = null) {}

    /** @return array<string, mixed> The props that the challenge and the confirmation share. */
    public function props(string $url): array
    {
        return [
            'provider' => $this->id,
            'providers' => $this->offered,
            'resendUrl' => $this->isCodeSent ? "{$url}/codes" : null,
            'url' => $url,
            ...($this->passkeyOptions === null ? [] : ['passkeyOptions' => $this->passkeyOptions]),
        ];
    }
}
