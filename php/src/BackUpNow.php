<?php

declare(strict_types=1);

namespace Halogen\Backup;

use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\ResourceAction;
use Halogen\Notification;
use Halogen\Schema\Icon;
use Halogen\Schema\Status;
use Illuminate\Cache\RateLimiting\Limit;
use Illuminate\Contracts\Console\Kernel;
use Spatie\Backup\Commands\BackupCommand;
use Throwable;

/**
 * Makes a whole backup on the `backups` queue, as `backup:run --isolated` does.
 *
 * @extends ResourceAction<Archive>
 */
final class BackUpNow extends ResourceAction
{
    // What the command answers while another run has its lock.
    private const int BUSY = 75;

    protected string $model = Archive::class;

    public function __construct(private readonly Backup $plugin, private readonly Kernel $artisan, private readonly Destinations $destinations) {}

    public function ability(): string
    {
        return 'backUp';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label(__('Back up now'))
            ->icon(Icon::DatabaseBackup)
            ->requiresConfirmation()
            ->modalDescription(__('It backs up the databases and the files on the queue, and this page follows it.'))
            ->rateLimit(Limit::perHour(5))
            ->queue('backups')
            ->timeout($this->plugin->timeout)
            ->withoutOverlapping();
    }

    public function handle(Input $input): ActionResult
    {
        try {
            $code = $this->artisan->call(BackupCommand::class, ['--isolated' => self::BUSY]);
        } catch (Throwable $error) {
            report($error);
            $code = BackupCommand::FAILURE;
        }
        $this->destinations->forget();

        return match ($code) {
            BackupCommand::SUCCESS => ActionResult::success(__('The backup is made.')),
            self::BUSY => ActionResult::notify(Notification::make(__('No backup was made: another one was running.'))->status(Status::Warning)),
            // The command reports its error, which may quote a disk's or a dump's.
            default => ActionResult::notify(Notification::make(__('The backup failed.'))->body(__('The log has the error.'))->status(Status::Danger)),
        };
    }
}
