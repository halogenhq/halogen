<?php

declare(strict_types=1);

namespace Halogen\ActivityLog;

use Halogen\Schema\ActivityKind;

/**
 * The events that the panel itself logs. An action's run goes by the action's name.
 *
 * @internal
 */
enum LoggedEvent: string
{
    case Created = 'created';
    case Updated = 'updated';
    case ValuesRestored = 'values_restored';
    case Deleted = 'deleted';
    case PageSaved = 'page_saved';
    case LoggedIn = 'logged_in';
    case LoggedOut = 'logged_out';
    case LoggedOutForInactivity = 'logged_out_for_inactivity';
    case LoginExpired = 'login_expired';
    case PasswordReset = 'password_reset';
    case PasswordChanged = 'password_changed';
    case OtherDevicesLoggedOut = 'other_devices_logged_out';
    case SecondFactorFailed = 'second_factor_failed';
    case SecondFactorEnabled = 'second_factor_enabled';
    case SecondFactorDisabled = 'second_factor_disabled';
    case RecoveryCodesRegenerated = 'recovery_codes_regenerated';
    case PasskeyAdded = 'passkey_added';
    case PasskeyRemoved = 'passkey_removed';
    case EmailChangeRequested = 'email_change_requested';
    case EmailChanged = 'email_changed';
    case EmailChangeReverted = 'email_change_reverted';
    case ImpersonationStarted = 'impersonation_started';
    case ImpersonationStopped = 'impersonation_stopped';
    case AccessTokenCreated = 'access_token_created';
    case AccessTokenRevoked = 'access_token_revoked';
    case AiClientAuthorized = 'ai_client_authorized';
    case AiClientRevoked = 'ai_client_revoked';
    case AiScopeElevated = 'ai_scope_elevated';
    case AccountDeleted = 'account_deleted';
    case AuthorizationDenied = 'authorization_denied';
    case ExportDownloaded = 'export_downloaded';
    case ImportStarted = 'import_started';
    case ImportFinished = 'import_finished';
    case ImportFailed = 'import_failed';
    case ImportCancelled = 'import_cancelled';

    public function kind(): ActivityKind
    {
        return match ($this) {
            self::Created => ActivityKind::Created,
            self::Updated, self::ValuesRestored, self::PageSaved => ActivityKind::Updated,
            self::Deleted => ActivityKind::Deleted,
            default => ActivityKind::Security,
        };
    }
}
