<?php

declare(strict_types=1);

namespace Halogen\Navigation;

use Halogen\Action\Page;
use Halogen\RelationManager;

/** A page of a record, which its other pages show as a tab. */
final readonly class SubNavigationPage
{
    /**
     * @param  class-string<RelationManager<*, *>>|null  $manager
     * @param  class-string<\Halogen\Resource<*>>|null  $nested
     */
    private function __construct(public ?Page $page, public ?string $manager = null, public ?string $nested = null) {}

    public static function view(): self
    {
        return new self(Page::View);
    }

    public static function edit(): self
    {
        return new self(Page::Edit);
    }

    /**
     * A page of its own for the records that the manager relates, for the users whom the policy's `view` allows.
     *
     * @param  class-string<RelationManager<*, *>>  $manager
     */
    public static function relation(string $manager): self
    {
        return new self(null, $manager);
    }

    /**
     * The list of a resource nested under the record, with the badge of a `HasNavigationBadge`.
     *
     * @param  class-string<\Halogen\Resource<*>>  $resource
     */
    public static function resource(string $resource): self
    {
        return new self(null, nested: $resource);
    }
}
