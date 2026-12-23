<?php

declare(strict_types=1);

namespace Halogen\Ai;

use Halogen\Schema\AiScope;

/**
 * What a program does with a resource.
 *
 * @internal
 */
enum ProgramOperation: string
{
    case ViewAny = 'viewAny';
    case View = 'view';
    case Create = 'create';
    case Update = 'update';
    case Delete = 'delete';
    case Run = 'run';
    case Relate = 'relate';

    public function scope(): AiScope
    {
        return match ($this) {
            self::ViewAny, self::View => AiScope::Read,
            self::Create, self::Update, self::Relate => AiScope::Write,
            self::Delete => AiScope::Delete,
            self::Run => AiScope::Actions,
        };
    }

    /** What the resource's policy is asked, beside what an action asks of its own. */
    public function ability(bool $isOnRecord): string
    {
        return match (true) {
            $this === self::Create => 'create',
            ! $isOnRecord => 'viewAny',
            $this === self::Update, $this === self::Relate => 'update',
            $this === self::Delete => 'delete',
            default => 'view',
        };
    }
}
