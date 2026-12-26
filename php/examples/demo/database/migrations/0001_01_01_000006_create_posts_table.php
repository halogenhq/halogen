<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('posts', function (Blueprint $table): void {
            $table->id();
            $table->foreignId('publication_id')->constrained()->cascadeOnDelete();
            $table->foreignId('user_id')->constrained()->cascadeOnDelete();
            $table->foreignId('reviewer_id')->nullable()->index()->constrained('users')->nullOnDelete();
            $table->foreignId('category_id')->nullable()->index()->constrained()->nullOnDelete();
            $table->foreignId('subcategory_id')->nullable()->index()->constrained('categories')->nullOnDelete();
            $table->string('title');
            $table->string('slug')->index();
            $table->string('seo_title')->nullable();
            $table->text('excerpt')->nullable();
            $table->longText('content')->nullable();
            $table->string('cover')->nullable()->index();
            $table->boolean('cover_licensed')->default(false);
            $table->string('stage')->default('draft');
            $table->timestamp('submitted_at')->nullable();
            $table->boolean('published')->default(false);
            $table->timestamp('published_at')->nullable();
            $table->date('expires_on')->nullable();
            $table->string('visibility')->default('public');
            $table->boolean('comments_enabled')->default(true);
            $table->boolean('featured')->default(false);
            $table->integer('reading_time')->nullable();
            $table->bigInteger('fee')->nullable();
            $table->string('canonical_url')->nullable();
            $table->bigInteger('lock_version')->default(0);
            $table->timestamps();

            $table->index(['publication_id', 'id']);
            $table->index(['publication_id', 'created_at']);
            $table->index(['publication_id', 'title']);
            // The order that the list opens in. PostgreSQL has to be told that a post without a date comes last, and SQLite how
            // the list compares text.
            $ordered = match (DB::getDriverName()) {
                'pgsql' => 'stage, (published_at is null)',
                'sqlite' => 'stage collate nocase',
                default => 'stage',
            };
            $table->rawIndex("publication_id, {$ordered}, published_at desc, id desc", 'posts_by_stage_and_date');
            $table->index(['publication_id', 'published_at']);
            $table->index(['publication_id', 'submitted_at']);
            $table->index(['publication_id', 'updated_at']);
            $table->index(['publication_id', 'user_id', 'id']);
            $table->index(['user_id', 'published']);
        });
    }
};
