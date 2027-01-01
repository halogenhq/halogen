<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Illuminate\Database\Eloquent\Model;

/**
 * Keeps a user's second factors in columns of their own, encrypted or hashed, and out of the model's JSON. Add those that
 * the panel offers to the users' table:
 *
 *     $table->text('app_authentication_secret')->nullable();
 *     $table->unsignedBigInteger('app_authentication_last_step')->nullable();
 *     $table->text('app_authentication_recovery_codes')->nullable();
 *     $table->boolean('has_email_authentication')->default(false);
 *     $table->json('halogen_passkeys')->nullable();
 *
 * @phpstan-require-extends Model
 */
trait MultiFactorAuthenticatable
{
    public function initializeMultiFactorAuthenticatable(): void
    {
        $this->mergeCasts([
            'app_authentication_secret' => 'encrypted',
            'app_authentication_last_step' => 'integer',
            'app_authentication_recovery_codes' => 'encrypted:array',
            'has_email_authentication' => 'boolean',
            'halogen_passkeys' => 'array',
        ]);
        $this->mergeHidden(['app_authentication_secret', 'app_authentication_last_step', 'app_authentication_recovery_codes', 'halogen_passkeys']);
    }

    /** Turns off every second factor of a user who lost theirs. A panel that requires one asks them to set it up again. */
    public function resetMultiFactorAuthentication(): void
    {
        $columns = ['app_authentication_secret', 'app_authentication_last_step', 'app_authentication_recovery_codes', 'has_email_authentication', 'halogen_passkeys'];
        $held = array_intersect($columns, array_keys($this->getAttributes()));
        $this->forceFill([...array_fill_keys($held, null), ...(in_array('has_email_authentication', $held, true) ? ['has_email_authentication' => false] : [])])->save();
    }
}
