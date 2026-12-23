<?php

declare(strict_types=1);

namespace Halogen\Action;

use Halogen\Http\NoRecord;
use Illuminate\Database\Eloquent\Model;

/**
 * An action of a page's header or of the user menu, in no transaction.
 *
 * @template TInput of Input = NoInput
 *
 * @extends ResourceAction<NoRecord, TInput>
 */
abstract class PageAction extends ResourceAction
{
    protected string $model = NoRecord::class;

    /**
     * The model whose policy holds the action's ability. A gate's own ability has none.
     *
     * @return class-string<Model>|null
     */
    public function abilityModel(): ?string
    {
        return null;
    }
}
