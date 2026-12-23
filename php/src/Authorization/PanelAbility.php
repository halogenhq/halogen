<?php

declare(strict_types=1);

namespace Halogen\Authorization;

use Illuminate\Database\Eloquent\Model;

/** A check that the panel makes, with what it protects. */
final readonly class PanelAbility
{
    /**
     * @internal
     *
     * @param  string|null  $slug  Of the resource or the page, with its cluster's before it. Null for the panel.
     * @param  string  $label  Of what it protects, in the language of the request.
     * @param  string  $asked  What the gate is asked for.
     * @param  class-string<Model>|array{}  $of  What it is asked about without a record.
     */
    public function __construct(
        public AbilitySubject $subject,
        public ?string $slug,
        public string $label,
        public PolicyAbility $ability,
        private string $asked,
        private string|array $of,
    ) {}

    /**
     * @internal
     *
     * @return array{string, class-string<Model>|array{}}
     */
    public function question(): array
    {
        return [$this->asked, $this->of];
    }

    /** @internal */
    public function is(self $other): bool
    {
        return $this->subject === $other->subject && $this->slug === $other->slug && $this->ability->name === $other->ability->name;
    }
}
