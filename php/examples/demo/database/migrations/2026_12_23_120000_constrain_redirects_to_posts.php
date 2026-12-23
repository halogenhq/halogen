<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        // A deleted post's kept links go with it, and an editor's stay.
        Schema::table('redirects', function (Blueprint $table): void {
            $table->foreign('post_id')->references('id')->on('posts')->cascadeOnDelete();
        });
    }
};
