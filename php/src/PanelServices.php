<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Accounts\Impersonation;
use Halogen\Accounts\MultiFactor\SecondFactorSession;
use Halogen\Collaboration\Documents;
use Halogen\Collaboration\DraftFiles;
use Halogen\Collaboration\DraftRelay;
use Halogen\Collaboration\Drafts;
use Halogen\Files\FileLinks;
use Halogen\Files\FileSaves;
use Halogen\Files\RecordFiles;
use Halogen\Files\Uploads;
use Halogen\Http\ActionSchema;
use Halogen\Http\ActionStates;
use Halogen\Http\CurrentPassword;
use Halogen\Http\FormAccess;
use Halogen\Http\FormRules;
use Halogen\Http\PanelAccess;
use Halogen\Http\PanelGuard;
use Halogen\Http\PanelNavigation;
use Halogen\Http\PanelValidator;
use Halogen\Http\RecordForm;
use Halogen\Http\RecordValues;
use Halogen\Http\RecordWriter;
use Halogen\Http\RelatedFields;
use Halogen\Http\RelatedItems;
use Halogen\Http\RelatedRecords;
use Halogen\Http\ResourceAccess;
use Halogen\Http\ResourceActions;
use Halogen\Tenancy\Subscription;
use Halogen\Tenancy\TenantOwnership;
use Illuminate\Contracts\Foundation\Application;

/**
 * The services that hold a panel, its resources or what its policies answer, for as long as one request or job.
 *
 * @internal
 */
final class PanelServices
{
    /** @var list<class-string> */
    public const array SCOPED = [
        ActionSchema::class,
        ActionStates::class,
        CurrentPassword::class,
        Documents::class,
        DraftFiles::class,
        DraftRelay::class,
        Drafts::class,
        FileLinks::class,
        FileSaves::class,
        FormAccess::class,
        FormRules::class,
        Impersonation::class,
        PanelAccess::class,
        PanelGuard::class,
        PanelNavigation::class,
        PanelResources::class,
        PanelValidator::class,
        RecordFiles::class,
        RecordForm::class,
        RecordValues::class,
        RecordWriter::class,
        RelatedFields::class,
        RelatedItems::class,
        RelatedRecords::class,
        ResourceAccess::class,
        ResourceActions::class,
        SecondFactorSession::class,
        Subscription::class,
        TenantOwnership::class,
        Uploads::class,
    ];

    /** Whoever puts another panel in the container, or other access, calls it before and after. */
    public static function forget(Application $app): void
    {
        foreach (self::SCOPED as $class) {
            $app->forgetInstance($class);
        }
    }
}
