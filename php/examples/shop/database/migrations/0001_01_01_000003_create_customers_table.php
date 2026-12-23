<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('customers', function (Blueprint $table): void {
            $table->id();
            $table->string('name')->index();
            $table->string('email')->unique();
            $table->string('phone', 32)->nullable();
            $table->string('country', 100)->index();
            $table->string('region', 100)->nullable();
            $table->date('birthday')->nullable();
            $table->json('newsletters')->nullable();
            $table->integer('discount')->default(0);
            $table->json('tags')->nullable();
            $table->json('addresses')->nullable();
            $table->json('contact_channels')->nullable();
            $table->timestamps();
            $table->softDeletes();

            $table->index('created_at');
        });
    }
};
