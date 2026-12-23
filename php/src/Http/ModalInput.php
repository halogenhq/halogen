<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\Action\BoundAction;
use Halogen\Action\Input;
use Halogen\Files\FileSaves;
use Halogen\Form\Field;
use Halogen\Resource;
use Illuminate\Database\Connection;
use Illuminate\Database\Eloquent\Model;
use SensitiveParameter;

/**
 * What a user submitted of an action's modal. A run gets it with the files that they uploaded stored.
 *
 * @internal
 */
final readonly class ModalInput
{
    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<Field>  $fields  Those that the user sees.
     * @param  array<string, mixed>  $values
     */
    public function __construct(
        private FileSaves $files,
        private Resource $resource,
        private BoundAction $action,
        private array $fields,
        #[SensitiveParameter] private array $values,
    ) {}

    /**
     * @template TResult
     *
     * @param  Connection|null  $transaction  The one whose transaction the run is in, or null for a run in none.
     * @param  Closure(Input): TResult  $run
     * @return TResult
     */
    public function handle(?Connection $transaction, Closure $run): mixed
    {
        return $this->files->storeModal($this->resource, $this->action, $this->fields, $this->values, $transaction, fn (array $values): mixed => $run($this->action->input($values)));
    }
}
