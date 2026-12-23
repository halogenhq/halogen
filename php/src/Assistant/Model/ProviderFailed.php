<?php

declare(strict_types=1);

namespace Halogen\Assistant\Model;

use RuntimeException;

/**
 * A step that the provider failed. It carries no text of the provider's, which may echo a key or the conversation, and
 * no previous exception, whose trace would.
 *
 * @internal
 */
final class ProviderFailed extends RuntimeException
{
    public function __construct(string $message, public readonly ?int $status = null)
    {
        parent::__construct($message);
    }

    public static function answered(int $status): self
    {
        return new self("The AI provider answered with status {$status}.", $status);
    }

    public static function lost(): self
    {
        return new self('The connection to the AI provider was lost.');
    }

    public static function ended(): self
    {
        return new self('The stream of the AI provider ended before the step did.');
    }

    public static function unreadable(): self
    {
        return new self('The AI provider sent an event that Halogen can\'t read.');
    }

    public static function refused(): self
    {
        return new self('The AI provider ended the step with an error.');
    }
}
