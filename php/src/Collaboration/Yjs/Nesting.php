<?php

declare(strict_types=1);

namespace Halogen\Collaboration\Yjs;

/**
 * How deep an update nests its elements. A reader of the document walks them, and a deeper one could exhaust it.
 *
 * @internal
 */
final class Nesting
{
    // As the editor's documents, whose sanitizer drops what is deeper.
    private const int MAX_DEPTH = 100;

    // The depth of a block that waits for the ones that place it.
    private const int PENDING = -1;

    /** @var array<int, array<int, int>> The depth of each block, by client and clock. */
    private array $depths = [];

    private function __construct(private readonly Update $update) {}

    /** A block names its parent by ID, so this follows the parents in a loop. */
    public static function isBounded(Update $update): bool
    {
        $nesting = new self($update);
        foreach ($update->clients as $blocks) {
            foreach ($blocks as $block) {
                if ($block->kind->isPlaced() && ! $nesting->bounds($block)) {
                    return false;
                }
            }
        }

        return true;
    }

    /** A block whose parent isn't here counts from the root: the draft is read again once the parent is merged in. */
    private function bounds(Block $first): bool
    {
        $stack = [$first];
        while ($stack !== []) {
            $block = $stack[count($stack) - 1];
            if (($this->depths[$block->client][$block->clock] ?? 0) > 0) {
                array_pop($stack);

                continue;
            }
            // Its neighbours have its parent.
            [$places, $levels] = $block->parent === null ? [[$block->origin, $block->rightOrigin], 0] : [[$block->parent], 1];
            $waits = false;
            $deepest = 0;
            foreach ($places as $id) {
                $on = $id instanceof BlockId ? $this->update->find($id) : null;
                if ($on === null || ! $on->kind->isPlaced()) {
                    continue;
                }
                $depth = $this->depths[$on->client][$on->clock] ?? null;
                if ($depth === self::PENDING) {
                    return false;
                }
                if ($depth === null) {
                    $stack[] = $on;
                    $waits = true;
                } else {
                    $deepest = max($deepest, $depth);
                }
            }
            if ($waits) {
                $this->depths[$block->client][$block->clock] = self::PENDING;

                continue;
            }
            $depth = max($deepest + $levels, 1);
            if ($block->kind === Kind::Type && $depth > self::MAX_DEPTH) {
                return false;
            }
            $this->depths[$block->client][$block->clock] = $depth;
            array_pop($stack);
        }

        return true;
    }
}
