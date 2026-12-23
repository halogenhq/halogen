<?php

declare(strict_types=1);

namespace Halogen\Backup;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;

/**
 * Streams an archive from its disk, once the user has confirmed their password.
 *
 * @extends Action<Archive>
 */
final class DownloadArchive extends Action
{
    protected string $model = Archive::class;

    public function __construct(private readonly Archives $archives) {}

    public function ability(): string
    {
        return 'download';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label(__('Download'))->icon(Icon::Download)->requiresPasswordConfirmation()->downloads();
    }

    public function handle(Model $archive, Input $input): ActionResult
    {
        $stored = $this->archives->stored($archive) ?? abort(404);
        $stream = $stored->stream();

        return ActionResult::download(response()->streamDownload(function () use ($stream): void {
            fpassthru($stream);
            fclose($stream);
        }, $archive->name, ['Content-Type' => 'application/zip', 'Content-Length' => (string) $archive->size]));
    }
}
