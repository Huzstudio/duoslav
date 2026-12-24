// Real browser → unchanged frontend → Caddy → Rust → live Cloudflare → PostgreSQL.
// No request interception, database identity seeding or auth/answer bypass.
const { chromium } = require('playwright');
const assert = require('node:assert/strict');
const base = process.env.DUOSLAV_E2E_BASE_URL || 'http://localhost:3330';
assert.equal(new URL(base).hostname, 'localhost', 'test runner is loopback only');
(async () => {
  const browser = await chromium.launch({headless:true});
  try {
    for(const viewport of [{width:1280,height:900},{width:393,height:851}]) {
      const context=await browser.newContext({baseURL:base,viewport,locale:'tr-TR',timezoneId:'Europe/Istanbul'});
      const page=await context.newPage();page.setDefaultTimeout(30000);
      const email=`browser-${viewport.width}-${Date.now()}@example.test`;
      const password='browser-test-password';
      await page.goto('/register');
      await page.getByText('Güvenlik kontrolü tamamlandı.',{exact:false}).last().waitFor({timeout:45000});
      await page.getByLabel('E-posta',{exact:true}).fill(email);
      await page.getByLabel('Şifre',{exact:true}).fill(password);
      const registration=page.waitForResponse(r=>r.url().endsWith('/api/v1/auth/register')&&r.request().method()==='POST');
      await page.getByRole('button',{name:'Hesap oluştur',exact:true}).click();
      const registered=await registration;assert.equal(registered.status(),200,await registered.text());
      const auth=await registered.json();assert.equal(auth.email_delivery,'outbox_not_sent');assert.equal(auth.user.email_verified,false);
      // Revoke the real registration session and authenticate again through the login widget/form.
      const loggedOut=await page.request.post(`${base}/api/v1/auth/logout`,{headers:{Origin:base,'X-CSRF-Token':auth.csrf_token},data:{}});assert.equal(loggedOut.status(),200);
      await page.goto('/login');
      await page.getByText('Güvenlik kontrolü tamamlandı.',{exact:false}).last().waitFor({timeout:45000});
      await page.getByLabel('E-posta',{exact:true}).fill(email);
      await page.getByLabel('Şifre',{exact:true}).fill(password);
      const login=page.waitForResponse(r=>r.url().endsWith('/api/v1/auth/login')&&r.request().method()==='POST');
      await page.getByRole('button',{name:'Giriş yap',exact:true}).click();
      const response=await login;assert.equal(response.status(),200,await response.text());
      const logged=await response.json();assert.equal(logged.user.id,auth.user.id);
      const onboard=await page.request.post(`${base}/api/v1/onboarding/complete`,{headers:{Origin:base,'X-CSRF-Token':logged.csrf_token},data:{goal:'daily',study_minutes:10,daily_goal:30,english_variant:'american',timezone:'Europe/Istanbul',start:'beginning'}});assert.equal(onboard.status(),200);
      const fixture=await page.request.get(`${base}/api/v1/lessons/__test_listening__`);assert.equal(fixture.status(),200);assert.equal((await fixture.json()).test_only,true);
      await page.goto('/lesson/__test_listening__');
      await page.getByRole('heading',{level:1,name:/TEST ONLY/}).waitFor();
      await page.getByRole('button',{name:'Alıştırmalara başla',exact:true}).click();
      await page.getByLabel('Cevabın',{exact:true}).fill('test');
      const answer=page.waitForResponse(r=>r.url().endsWith('/answers')&&r.request().method()==='POST');
      await page.getByRole('button',{name:'Kontrol et',exact:true}).click();
      const assessed=await answer;assert.equal((await assessed.json()).xp_awarded,0);
      await page.getByRole('button',{name:'Devam',exact:true}).click();
      const skipResponse=page.waitForResponse(r=>r.url().endsWith('/skip')&&r.request().method()==='POST');
      await page.getByRole('button',{name:'Şu an dinleyemiyorum',exact:true}).click();
      const skipped=await skipResponse;assert.equal(skipped.status(),200);const result=await skipped.json();
      assert.equal(result.result,'skipped');assert.equal(result.xp_awarded,0);assert.equal(result.counts_toward_accuracy,false);assert.equal(result.listening_assessed,false);
      await page.getByText('Atlandı',{exact:true}).waitFor();
      const completion=page.waitForResponse(r=>r.url().endsWith('/complete')&&r.request().method()==='POST');
      await page.getByRole('button',{name:'Dersi bitir',exact:true}).click();
      const done=await completion;assert.equal(done.status(),200);const completed=await done.json();assert.equal(completed.skipped_count,1);assert.equal(completed.xp_awarded,0);assert.equal(completed.listening_assessed,false);
      const curriculum=await (await page.request.get(`${base}/api/v1/curriculum`)).json();assert.equal(curriculum.lessons.length,335);assert(!curriculum.lessons.some(l=>l.id==='__test_listening__'));
      console.log(`PASS ${viewport.width}px: real widget/API registration + login, actual UI skip/completion, zero XP, no fixture curriculum publication`);
      await context.close();
    }
  } finally {await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;});
