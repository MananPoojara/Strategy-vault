// Writes the landing page's own small data file from the full library of a running site, so the page need not load the library.
// Run after every release and after every library-progress refresh:
//   VAULT_EMAIL=... VAULT_PASSWORD=... PLAYWRIGHT=<dir with playwright-core> CHROME=<browser> node scripts/landing-snapshot.mjs <site url> <frontend-data>/landing.json
import {createRequire} from 'node:module';
import {rename,writeFile} from 'node:fs/promises';
const [site,out]=process.argv.slice(2),{VAULT_EMAIL:email,VAULT_PASSWORD:password,PLAYWRIGHT,CHROME}=process.env;
if(!site||!out||!email||!password||!PLAYWRIGHT)throw Error('Needs the site url, the output file, VAULT_EMAIL, VAULT_PASSWORD and PLAYWRIGHT.');
const {chromium}=createRequire(PLAYWRIGHT.replace(/\/?$/,'/'))('playwright-core'),base=new URL('/',site).href;
const browser=await chromium.launch({executablePath:CHROME||undefined,args:['--no-sandbox']});
try{
 const context=await browser.newContext(),page=await context.newPage();
 const signIn=await context.request.post(base+'api/auth/sign-in/email',{data:{email,password},headers:{Origin:new URL(base).origin}});
 if(!signIn.ok())throw Error('Sign-in failed: '+signIn.status());
 await page.goto(base+'?home=old#/',{waitUntil:'commit'}); // the previous landing page always loads the full library
 await page.waitForFunction(()=>window.VaultRuntime?.landing?.()?.covers?.length,null,{timeout:90000});
 const data=await page.evaluate(async()=>{
  const get=async u=>{const r=await fetch(u,{cache:'no-cache'});if(!r.ok)throw Error(u+' '+r.status);return r.json();};
  const [catalogue,share,progress]=await Promise.all([get('data/research-catalogue.json'),get('data/research-share-count.json'),get('data/research-progress.json')]);
  const {reader,faces,covers,asOf}=window.VaultRuntime.landing();
  return {schema:1,asOf,proof:{books:catalogue.source.books,authors:share.authors.distinct_author_names,coded:progress.totals.strategies,tested:progress.totals.verified},faces,covers,reader};
 });
 // Never replace a good file with a partial one.
 if(!/^int-/.test(data.asOf)||data.covers.length<48||data.faces.length<5||!Object.values(data.proof).every(n=>Number.isInteger(n)&&n>0))throw Error('Incomplete library data; the file was not written.');
 const text=JSON.stringify(data);
 await writeFile(out+'.tmp',text);await rename(out+'.tmp',out);
 console.log(`landing.json ${text.length} bytes, ${data.covers.length} covers, as of ${data.asOf}`,data.proof);
}finally{await browser.close();}
