<?php

declare(strict_types=1);

namespace Halogen\Assistant\Model;

use Laravel\Ai\Responses\Data\FinishReason;

/**
 * A step of the model, once it ended.
 *
 * @internal
 */
final readonly class ModelAnswer
{
    /**
     * @param  list<ModelCall>  $calls
     * @param  list<array<string, mixed>>  $replay  The provider's own reasoning, which goes back within the run.
     */
    public function __construct(
        public string $text,
        public array $calls,
        public FinishReason $reason,
        public array $replay = [],
    ) {}
}
