#![cfg(feature = "keyed-ledger")]
// Independent review controls. Synthetic state tests storage, not consensus validity.
use postfiat_types::{Account, LedgerState};
use postfiat_types::keyed_ledger::{decode, entries, Changes, Mirror, Rows};

fn seed() -> LedgerState {
    serde_json::from_str(include_str!("fixtures/all_ledger_fields.json")).unwrap()
}
fn slot(tag: u8, n: u64) -> Vec<u8> {
    [&[tag][..], &n.to_be_bytes()].concat()
}
fn apply(rows: &mut Rows, delta: &Changes) {
    for (k,v) in delta {
        if let Some(v) = v { rows.insert(k.clone(),v.clone()); } else { rows.remove(k); }
    }
}
fn checkpoint(ledger: &mut LedgerState, mirror: &mut Mirror) -> Changes {
    let mut independently_applied = mirror.rows().clone();
    let delta = mirror.advance(ledger).unwrap();
    apply(&mut independently_applied,&delta);
    assert_eq!(independently_applied,entries(ledger).unwrap());
    assert_eq!(mirror.rows(),&independently_applied);
    assert_eq!(decode(&independently_applied).unwrap(),*ledger);
    delta
}

#[test]
fn golden_keys_preserve_empty_unicode_duplicate_and_zero_identity() {
    let mut l=LedgerState::empty();
    for k in ["", "é", "e\u{301}", "\0", "a/b"] { l.collected_private_fees.insert(k.into(),0); }
    l.accounts.push(Account::new("duplicate",0,None));
    l.accounts.push(Account::new("duplicate",u64::MAX,None));
    l.fastswap_activation_height=Some(0);
    let rows=entries(&l).unwrap();
    assert_eq!(rows.len(),8);
    for k in [vec![25],vec![25,0xc3,0xa9],vec![25,b'e',0xcc,0x81],vec![25,0],vec![25,b'a',b'/',b'b']] {
        assert_eq!(rows.get(&k).unwrap(),b"0");
    }
    assert_ne!(rows[&slot(1,0)],rows[&slot(1,1)]);
    assert_eq!(rows[&vec![41]],b"0");
    assert_eq!(decode(&rows).unwrap(),l);
    let mut bad=rows.clone();bad.insert(vec![41],b"0\n".to_vec());assert!(decode(&bad).is_err());
    let mut bad=rows.clone();bad.remove(&slot(1,0));assert!(decode(&bad).is_err());
    let mut bad=rows;bad.insert(vec![25,0xff],b"0".to_vec());assert!(decode(&bad).is_err());
}

#[test]
fn positional_middle_deletion_and_reorder_are_not_identity_keyed() {
    let mut l=LedgerState::new((0..6).map(|i|Account::new(format!("a{i}"),i,None)).collect());
    let mut m=Mirror::new(&mut l).unwrap();
    l.accounts.remove(1);
    let d=checkpoint(&mut l,&mut m);
    assert_eq!(d.len(),5);assert_eq!(d[&slot(1,5)],None);
    assert!(!d.contains_key(&slot(1,0)));
    l.accounts.reverse();assert_eq!(checkpoint(&mut l,&mut m).len(),4);
    l.accounts.swap_remove(1);assert_eq!(checkpoint(&mut l,&mut m).len(),2);
    l.accounts.truncate(1);assert_eq!(checkpoint(&mut l,&mut m).len(),3);
    l.accounts.clear();assert_eq!(checkpoint(&mut l,&mut m).len(),1);
    assert!(checkpoint(&mut l,&mut m).is_empty());
}

#[test]
fn deterministic_mixed_mutations_match_full_projection_after_each_epoch() {
    let mut l=LedgerState::empty();let mut m=Mirror::new(&mut l).unwrap();let mut x=559u64;
    for i in 0..512 {
        x=x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        match (x>>32)%12 {
            0=>l.accounts.push(Account::new(format!("{i}"),x,None)),
            1=>{l.accounts.pop();},
            2=>l.accounts.reverse(),
            3=>l.accounts.retain(|a|a.balance%3!=0),
            4=>l.accounts.sort_by_key(|a|a.balance%7),
            5=>{if let Some(a)=l.accounts.iter_mut().find(|a|a.balance%2==0){a.sequence+=1;}},
            6=>{for a in l.accounts.iter_mut().filter(|a|a.balance%2==1){a.sequence+=1;}},
            7=>{l.collected_private_fees.insert(format!("k{}",x%9),x);},
            8=>{l.collected_private_fees.remove(&format!("k{}",x%9));},
            9=>{*l.collected_private_fees.entry("entry".into()).or_insert(0)+=1;},
            10=>{if let Some(a)=l.accounts.first_mut(){a.balance^=x;}},
            _=>{l.fastswap_activation_height=if i%2==0 {Some(x)}else{None};},
        }
        checkpoint(&mut l,&mut m);
    }
    println!("512 deterministic mixed-operation epochs matched full projection");
}

#[test]
fn discarded_and_old_branches_and_cross_namespace_swaps_are_isolated() {
    let mut l=seed();let mut m=Mirror::new(&mut l).unwrap();
    let mut old=l.clone();let mut discard=l.clone();
    discard.accounts.clear();discard.fastpay_recovery_reveals.clear();
    assert!(checkpoint(&mut l,&mut m).is_empty());
    l.collected_private_fees.insert("live".into(),42);
    checkpoint(&mut l,&mut m);
    old.accounts[0].balance=77;
    checkpoint(&mut old,&mut m);
    assert!(!old.collected_private_fees.contains_key("live"));
    old.collected_private_fees.insert("fee".into(),3);
    old.used_nft_serials.insert("serial".into(),8);
    checkpoint(&mut old,&mut m);
    std::mem::swap(&mut old.collected_private_fees,&mut old.used_nft_serials);
    checkpoint(&mut old,&mut m);
    assert_eq!(old.collected_private_fees["serial"],8);
    let mut decoded:LedgerState=serde_json::from_slice(&serde_json::to_vec(&old).unwrap()).unwrap();
    decoded.collected_private_fees.clear();checkpoint(&mut decoded,&mut m);
}

#[test]
fn certificate_and_metadata_changes_have_separate_rows_and_required_pairing() {
    let mut l=seed();let mut m=Mirror::new(&mut l).unwrap();
    let cert=l.fastpay_version_fences[0].certificate.take().unwrap();
    let d=checkpoint(&mut l,&mut m);assert_eq!(d,[(slot(55,0),None)].into_iter().collect());
    l.fastpay_version_fences[0].certificate=Some(cert);
    assert_eq!(checkpoint(&mut l,&mut m).keys().cloned().collect::<Vec<_>>(),vec![slot(55,0)]);
    l.fastpay_version_fences[0].decided_at_height=8;
    assert_eq!(checkpoint(&mut l,&mut m).keys().cloned().collect::<Vec<_>>(),vec![slot(31,0)]);
    let mut missing=entries(&l).unwrap();missing.remove(&slot(54,0));assert!(decode(&missing).is_err());
    let mut orphan=entries(&l).unwrap();orphan.remove(&slot(30,0));assert!(decode(&orphan).is_err());
    let other=l.fastpay_version_fences[0].clone();l.fastpay_version_fences.push(other);
    l.fastpay_version_fences[1].decided_at_height=9;checkpoint(&mut l,&mut m);
    l.fastpay_version_fences.remove(0);let d=checkpoint(&mut l,&mut m);
    assert_eq!(d.len(),3);assert_eq!(d[&slot(31,1)],None);assert_eq!(d[&slot(55,1)],None);
}

#[test]
fn nested_mutable_option_and_map_values_are_detected() {
    let mut l=seed();let mut m=Mirror::new(&mut l).unwrap();
    l.solana_route.as_mut().unwrap().client.epoch=9;
    assert_eq!(checkpoint(&mut l,&mut m).keys().cloned().collect::<Vec<_>>(),vec![vec![45]]);
    for route in l.additional_solana_routes.values_mut(){route.client.epoch=10;}
    assert_eq!(checkpoint(&mut l,&mut m).keys().cloned().collect::<Vec<_>>(),vec![vec![46,b'k']]);
    l.solana_route=postfiat_types::ledger_option(None);
    assert_eq!(checkpoint(&mut l,&mut m),[(vec![45],None)].into_iter().collect());
    l.additional_solana_routes.get_mut("k").unwrap().profile.route_epoch=7;
    checkpoint(&mut l,&mut m);
}

#[test]
fn replacing_every_field_clears_all_55_namespaces_without_phantom_rows() {
    let mut l=seed();let before=entries(&l).unwrap();
    let tags:std::collections::BTreeSet<_>=before.keys().map(|k|k[0]).collect();
    assert_eq!(tags,(1..=55).collect());
    let mut m=Mirror::new(&mut l).unwrap();
    l=LedgerState::empty();let d=checkpoint(&mut l,&mut m);
    assert_eq!(d.len(),before.len());assert!(d.values().all(Option::is_none));
    l=seed();checkpoint(&mut l,&mut m);assert_eq!(m.rows(),&before);
}

#[test]
fn stable_sort_matches_standard_vec_for_all_720_permutations() {
    fn permute(a:&mut [usize],i:usize,count:&mut usize){
        if i==a.len(){
            let mut l=LedgerState::new(a.iter().map(|i|Account::new(i.to_string(),(*i%3)as u64,None)).collect());
            let mut expected=l.accounts.to_vec();expected.sort_by_key(|a|a.balance);
            let mut m=Mirror::new(&mut l).unwrap();l.accounts.sort_by_key(|a|a.balance);
            assert_eq!(l.accounts.as_slice(),expected);checkpoint(&mut l,&mut m);*count+=1;return;
        }
        for j in i..a.len(){a.swap(i,j);permute(a,i+1,count);a.swap(i,j);}
    }
    let mut n=0;permute(&mut[0,1,2,3,4,5],0,&mut n);assert_eq!(n,720);
    println!("720 permutations match stable Vec sort and row replay");
}

#[test]
fn negative_control_dropping_one_write_is_detected_by_full_oracle() {
    let mut l=LedgerState::empty();let mut m=Mirror::new(&mut l).unwrap();let mut faulty=m.rows().clone();
    l.accounts.push(Account::new("new",7,None));l.collected_private_fees.insert("fee".into(),3);
    let mut d=m.advance(&mut l).unwrap();d.remove(&slot(1,0));apply(&mut faulty,&d);
    assert_ne!(faulty,entries(&l).unwrap());assert_ne!(decode(&faulty).unwrap(),l);
}
