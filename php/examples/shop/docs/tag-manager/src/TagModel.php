<?php

declare(strict_types=1);

namespace Acme\TagManager;

// #region extending/publish-a-plugin/model-of-the-application
use Illuminate\Database\Eloquent\Model;

/**
 * What the tag manager needs from the application's tags.
 *
 * @property string $name
 *
 * @phpstan-require-extends Model
 */
interface TagModel {}
// #endregion extending/publish-a-plugin/model-of-the-application
