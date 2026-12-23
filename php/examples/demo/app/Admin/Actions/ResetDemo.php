<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\NoInput;
use Halogen\Action\PageAction;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Illuminate\Cache\RateLimiting\Limit;
use Illuminate\Support\Facades\Process;

/**
 * Puts a public deployment's data back to the seed, for a visitor who wants to start over. The deployment names the
 * command that does so.
 *
 * @extends PageAction<NoInput>
 */
final class ResetDemo extends PageAction
{
    public function ability(): string
    {
        return 'reset-demo';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label(__('Reset the demo'))
            ->pastLabel(__("Reset the demo's data"))
            ->icon(Icon::RotateCcw)
            ->color(Color::Danger)
            ->requiresConfirmation()
            ->modalDescription(__("Every visitor's changes and uploads are deleted, the sample data comes back, and everyone signs in again."))
            ->rateLimit(Limit::perMinute(1));
    }

    public function handle(Input $input): ActionResult
    {
        // The reset runs to its end when the visitor leaves the page meanwhile.
        ignore_user_abort(true);
        Process::timeout(300)->run(config()->string('services.demo.reset_command'))->throw();

        // The page may show a record that is gone.
        return ActionResult::none()->redirect('/admin');
    }
}
