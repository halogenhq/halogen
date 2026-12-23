<?php

declare(strict_types=1);

namespace Halogen\Action;

/** A keyboard shortcut. One of a character alone doesn't run while a field has the focus. */
final readonly class KeyBinding
{
    private function __construct(private Key $key, private bool $isPrimary = false, private bool $isAlt = false, private bool $isShift = false) {}

    public static function make(Key $key): self
    {
        return new self($key);
    }

    /** Holds ⌘ on Apple devices, and Ctrl elsewhere. */
    public function primary(): self
    {
        return new self($this->key, true, $this->isAlt, $this->isShift);
    }

    public function alt(): self
    {
        return new self($this->key, $this->isPrimary, true, $this->isShift);
    }

    public function shift(): self
    {
        return new self($this->key, $this->isPrimary, $this->isAlt, true);
    }

    /** @internal */
    public function shortcut(): string
    {
        // Shift and / type a question mark, which is what the browser reports.
        $isQuestion = $this->isShift && ! $this->isAlt && $this->key === Key::Slash;

        return ($this->isPrimary ? 'mod+' : '').($this->isAlt ? 'alt+' : '').($this->isShift && ! $isQuestion ? 'shift+' : '').($isQuestion ? '?' : $this->key->value);
    }

    /**
     * @internal
     *
     * @return string|null What the binding does already on every page.
     */
    public function taken(): ?string
    {
        return match (true) {
            // It also presses the button that has the focus.
            $this->key === Key::Enter && ! $this->isPrimary && ! $this->isAlt => 'presses the focused button',
            default => [
                'mod+k' => 'opens the command palette',
                '?' => 'opens the keyboard shortcuts',
                'mod+j' => 'opens the assistant',
                'mod+b' => 'shows or hides the sidebar',
            ][$this->shortcut()] ?? null,
        };
    }

    /**
     * @internal
     *
     * @param  non-empty-list<self>  $bindings
     */
    public static function written(array $bindings): string
    {
        $rank = fn (self $one): array => [$one->isPrimary, $one->isAlt, $one->isShift, array_search($one->key, Key::cases(), true)];
        usort($bindings, fn (self $one, self $other): int => $rank($one) <=> $rank($other));

        return implode(' ', array_unique(array_map(fn (self $one): string => $one->shortcut(), $bindings)));
    }
}
