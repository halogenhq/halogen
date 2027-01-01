<?php

declare(strict_types=1);

namespace Halogen\Accounts\MultiFactor;

use Closure;
use Halogen\Accounts\MultiFactorAuthenticatable;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Model;
use LogicException;

/**
 * Reads and writes the columns of {@see MultiFactorAuthenticatable}.
 *
 * @internal
 */
final class FactorColumns
{
    public const string SECRET = 'app_authentication_secret';

    public const string STEP = 'app_authentication_last_step';

    public const string RECOVERY = 'app_authentication_recovery_codes';

    public const string EMAIL = 'has_email_authentication';

    public const string PASSKEYS = 'halogen_passkeys';

    private const array ALL = [self::SECRET, self::STEP, self::RECOVERY, self::EMAIL, self::PASSKEYS];

    public static function has(Authenticatable $user, string $column): bool
    {
        return ! in_array(self::raw($user, $column), [null, false, 0, '0', '', '[]', '{}'], true);
    }

    /** @return array<mixed> */
    public static function list(Authenticatable $user, string $column): array
    {
        $held = self::raw($user, $column) === null ? null : self::model($user)->getAttribute($column);

        return is_array($held) ? $held : [];
    }

    public static function text(Authenticatable $user, string $column): ?string
    {
        $held = self::raw($user, $column) === null ? null : self::model($user)->getAttribute($column);

        return is_string($held) ? $held : null;
    }

    /**
     * Changes the user's row as the database holds it, one request at a time.
     *
     * @param  Closure(Model&Authenticatable): bool  $change  Whether to save what it set.
     */
    public static function change(Authenticatable $user, Closure $change): bool
    {
        $model = self::model($user);

        return $model->getConnection()->transaction(function () use ($model, $change): bool {
            $held = $model->newQueryWithoutScopes()->whereKey($model->getKey())->lockForUpdate()->firstOrFail();

            if (! $change($held) || ! $held->saveQuietly()) {
                return false;
            }
            // The rest of the request reads the user that the guard holds.
            $model->setRawAttributes([...$model->getAttributes(), ...$changes = array_intersect_key($held->getAttributes(), array_flip(self::ALL))]);
            $model->syncOriginalAttributes(array_keys($changes));

            return true;
        });
    }

    public static function model(Authenticatable $user): Model&Authenticatable
    {
        return $user instanceof Model ? $user : throw new LogicException('Multi-factor authentication needs an Eloquent model, and '.$user::class.' is none.');
    }

    // A provider that selects no such column would otherwise log the user in without their second factor.
    private static function raw(Authenticatable $user, string $column): mixed
    {
        $model = self::model($user);
        $attributes = $model->getAttributes();
        if (! array_key_exists($column, $attributes) && ! $model->wasRecentlyCreated) {
            throw new LogicException($model::class." has no column [{$column}], which holds a second factor: add it to its table, as ".MultiFactorAuthenticatable::class.' shows.');
        }

        return $attributes[$column] ?? null;
    }
}
