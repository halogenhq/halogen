<?php

declare(strict_types=1);

namespace Halogen\Ai\Tools;

/**
 * What the user is asked to approve. It is checked, and nothing ran.
 *
 * @internal
 */
final readonly class Proposal
{
    /**
     * @param  string|null  $page  The URL of the panel's own modal for it, where a page has one.
     * @param  list<string>  $keys  Those of the records that it writes.
     * @param  string|null  $version  The record's that the user was asked about, where the call sent none.
     * @param  Writes|null  $writes  Null for a caller that asks with the message alone.
     */
    public function __construct(public string $message, public ?string $page, public array $keys, public ?string $version = null, public ?Writes $writes = null) {}

    /**
     * The call's arguments on the records that the question named, since what a selection matches may change until the
     * user answers.
     *
     * @param  array<string, mixed>  $arguments
     * @return array<string, mixed>
     */
    public function hold(array $arguments): array
    {
        // A null argument is one that the call leaves out.
        $arguments = array_filter($arguments, fn (mixed $value): bool => $value !== null);
        $sent = $arguments['keys'] ?? null;
        if (isset($arguments['relationship'])) {
            $arguments['keys'] = $this->keys;
        } elseif (isset($arguments['selection']) || is_array($sent) && count($sent) > 1) {
            unset($arguments['keys']);
            $arguments['selection'] = ['keys' => $this->keys];
        } elseif ($sent !== null && $sent !== []) {
            $arguments['keys'] = $this->keys;
        }

        return $this->version === null ? $arguments : [...$arguments, 'version' => $this->version];
    }
}
