import {expect,it} from "vitest";
import {renderToStaticMarkup} from "react-dom/server";
import {BookCard} from "../src/components/BookCard";
import type {BookCard as Model} from "../src/state/store";

const book:Model={id:"connors-stw",kind:"catalogue",title:"Short Term Trading Strategies That Work",author:"Larry Connors",summary:"Connors & Alvarez, 2008 · RSI(2).",year:"2008",scope:"trading",categories:["rule-based"],href:"#/book/connors-stw",live:true,progressStatus:"backtested",progressLabel:"Backtested",progressReason:"At least one strategy has an available computed result."};

it("shows the official cover when the app holds one, with the book's link, status, topics and notes",()=>{
 const html=renderToStaticMarkup(<BookCard book={{...book,cover:"data/covers/connors-stw.jpg"}}/>);
 expect(html).toContain('data-library-book="connors-stw"');expect(html).toContain('<img src="data/covers/connors-stw.jpg" alt="" loading="lazy"/>');
 expect(html).not.toContain("lb-made");expect(html.match(/href="#\/book\/connors-stw"/g)).toHaveLength(3);
 // the cover is a pointer shortcut only; the title link is the keyboard and screen-reader stop
 expect(html).toContain('class="lb-cover" href="#/book/connors-stw" tabindex="-1" aria-hidden="true"');
 for(const text of ["Backtested","At least one strategy has an available computed result.","Rule-based","Larry Connors","2008","Connors &amp; Alvarez, 2008 · RSI(2).","Open book &amp; rules"])expect(html).toContain(text);
});
it("sets a typographic cover, never a picture, when no official cover exists",()=>{
 const html=renderToStaticMarkup(<BookCard book={{...book,cover:"",year:"Edition year unconfirmed",categories:[],scope:"pending",live:false}}/>);
 expect(html).not.toContain("<img");expect(html).toMatch(/<span class="lb-made" style="--tint:#[0-9A-F]{6};--acc:#[0-9A-F]{6}">/);
 expect(html).toContain('<b class="s">Short Term Trading Strategies That Work</b>');expect(html).toContain('<span class="yr"></span>');
 expect(html).toContain("Market relevance review pending");expect(html).toContain("Open reading page");expect(html).toContain("Edition year unconfirmed");
});
