<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Action\BoundAction;
use Halogen\Action\Input;
use Halogen\Resource;
use Illuminate\Database\Eloquent\Model;

/** @internal */
final readonly class BulkRun
{
    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<string>  $versions
     * @param  bool  $isLink  Whether a one-time link asks for the file, once a toast named its records.
     */
    public function __construct(
        public Resource $resource,
        public BoundAction $action,
        public Input $input,
        public array $versions,
        public string $batch,
        public ?UndoLog $undo = null,
        public bool $isLink = false,
    ) {}

    public function isDownload(): bool
    {
        return $this->action->own()->isDownload ?? false;
    }
}
