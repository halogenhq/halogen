<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Wire;

use Halogen\Ai\AiAccess;
use Halogen\Api\ApiAccess;
use Halogen\Eloquent\Columns;
use Halogen\ResourceWithoutPages;
use Halogen\Tests\Fixtures\Models\Comment;
use Halogen\Tests\Fixtures\Models\Post;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Validation\Rule;

/** @extends ResourceWithoutPages<Comment> */
final class FeedCommentResource extends ResourceWithoutPages
{
    protected string $model = Comment::class;

    protected ?string $input = PostedComment::class;

    public function represent(Model $comment): CommentLine
    {
        return new CommentLine($comment->post_id, $comment->body);
    }

    public function rules(?Model $comment): array
    {
        return ['post_id' => [Rule::exists(Post::class, 'id')], 'body' => ['max:40']];
    }

    public function api(Columns $comment): ApiAccess
    {
        return ApiAccess::read()->create()->update()->delete();
    }

    public function ai(Columns $comment): AiAccess
    {
        return AiAccess::read()->create()->update()->delete();
    }
}
