<?php

declare(strict_types=1);

namespace Halogen\Testing;

use PHPUnit\Framework\Assert;
use stdClass;

/** @internal */
trait AssertsCustomProps
{
    /**
     * Checks the props that the page gives a component of the host's against the `<name>.schema.json` beside it, which its
     * types come from. Fails where the page shows no such component too.
     */
    public function assertCustomProps(string $component, string $schema): self
    {
        $found = [];
        self::findProps($this->props, $component, $found);
        Assert::assertNotSame([], $found, "The page shows no component [{$component}] with props.");
        $problems = array_map(fn (mixed $props): array => ContractValidator::describes($schema, $props, "the props of [{$component}]"), $found);
        $problems = array_merge(...$problems);
        Assert::assertSame([], $problems, implode("\n", $problems));

        return $this;
    }

    /** @param list<mixed> $found */
    private static function findProps(mixed $value, string $component, array &$found): void
    {
        if ($value instanceof stdClass && ($value->component ?? null) === $component && property_exists($value, 'props')) {
            $found[] = $value->props;
        }
        foreach (is_array($value) || $value instanceof stdClass ? (array) $value : [] as $held) {
            self::findProps($held, $component, $found);
        }
    }
}
