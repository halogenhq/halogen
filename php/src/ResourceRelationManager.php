<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Schema\Operation;

/**
 * The records of a nested resource among the relation managers of its parent, with the table, the actions and the policy of
 * the nested resource. Its tab has the resource's navigation label and icon.
 */
final class ResourceRelationManager
{
    /** @internal */
    public private(set) bool $isEager = false;

    /** @internal */
    public private(set) bool $isReadOnly = true;

    /**
     * @internal
     *
     * @var list<Operation>
     */
    public private(set) array $hiddenOn = [];

    /** @param class-string<Resource<*>> $resource */
    private function __construct(public readonly string $resource) {}

    /** @param class-string<Resource<*>> $resource */
    public static function make(string $resource): self
    {
        return new self($resource);
    }

    /** Loads the table with the page, rather than once its tab opens. */
    public function eager(): self
    {
        $this->isEager = true;

        return $this;
    }

    /** Gives the parent's View page every action of the nested resource, rather than its own and those that only read. */
    public function withoutReadOnly(): self
    {
        $this->isReadOnly = false;

        return $this;
    }

    /** Leaves the manager out of the parent's View or edit page. */
    public function hiddenOn(Operation ...$operations): self
    {
        $this->hiddenOn = array_values($operations);

        return $this;
    }
}
