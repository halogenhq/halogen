<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;

/** Relation managers that share a tab. */
final class RelationGroup
{
    /** @internal */
    public private(set) Icon|CustomIcon|null $icon = null;

    /** @param non-empty-list<class-string<RelationManager<*, *>>|ResourceRelationManager> $managers */
    private function __construct(public readonly string $label, public readonly array $managers) {}

    /** @param non-empty-list<class-string<RelationManager<*, *>>|ResourceRelationManager> $managers */
    public static function make(string $label, array $managers): self
    {
        return new self($label, $managers);
    }

    public function icon(Icon|CustomIcon $icon): self
    {
        $this->icon = $icon;

        return $this;
    }
}
