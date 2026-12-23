<?php

declare(strict_types=1);

namespace Docs\Plugins\Tagged;

// #region extending/publish-a-plugin/application-tag-model
use Acme\TagManager\TagModel;
use Illuminate\Database\Eloquent\Attributes\UsePolicy;
use Illuminate\Database\Eloquent\Model;

#[UsePolicy(TagPolicy::class)]
final class Tag extends Model implements TagModel {}
// #endregion extending/publish-a-plugin/application-tag-model
