<?php

declare(strict_types=1);

namespace Halogen\Ai;

use Halogen\Api\Api;

/**
 * What a panel serves to programs, and the tokens that they sign in with.
 *
 * @internal
 */
final readonly class ProgramSettings
{
    public const int LONGEST_LIFETIME = 90;

    public function __construct(public ?Api $api = null, public bool $hasTokens = false, public int $maxTokenLifetime = self::LONGEST_LIFETIME) {}

    public function servesPrograms(): bool
    {
        return $this->api !== null;
    }
}
