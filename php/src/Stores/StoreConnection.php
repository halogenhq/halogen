<?php

declare(strict_types=1);

namespace Halogen\Stores;

use Closure;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Database\Connection;
use LogicException;
use Throwable;

/**
 * Stands for the database where a store keeps the records, which has no transaction to roll back. It runs what waits for a
 * commit as soon as the store has written, and refuses every query.
 *
 * @internal
 */
#[Scoped]
final class StoreConnection extends Connection
{
    /** @var list<callable(): mixed> */
    private array $onCommit = [];

    /** @var list<callable(): mixed> */
    private array $onRollBack = [];

    private bool $isWriting = false;

    public function __construct()
    {
        parent::__construct(static fn () => throw new LogicException('The records of a store are in no table that a query reads.'));
    }

    public function transaction(Closure $callback, $attempts = 1): mixed
    {
        $outer = [$this->onCommit, $this->onRollBack, $this->isWriting];
        [$this->onCommit, $this->onRollBack, $this->isWriting] = [[], [], true];
        try {
            $result = $callback($this);
            $this->wrote();

            return $result;
        } catch (Throwable $failure) {
            foreach ($this->onRollBack as $undo) {
                $undo();
            }

            throw $failure;
        } finally {
            [$this->onCommit, $this->onRollBack, $this->isWriting] = $outer;
        }
    }

    /** The store keeps what it wrote, whatever fails from here on. */
    public function wrote(): void
    {
        [$committed, $this->onCommit, $this->onRollBack] = [$this->onCommit, [], []];
        foreach ($committed as $callback) {
            $callback();
        }
    }

    public function afterCommit($callback): void
    {
        if ($this->isWriting) {
            $this->onCommit[] = $callback;
        } else {
            $callback();
        }
    }

    public function afterRollBack($callback): void
    {
        if ($this->isWriting) {
            $this->onRollBack[] = $callback;
        }
    }
}
